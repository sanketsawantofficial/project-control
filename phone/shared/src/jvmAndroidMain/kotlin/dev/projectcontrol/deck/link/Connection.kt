// The phone's encrypted connection to its PC: TLS that trusts one certificate only, the
// PC's, checked by its SHA-256 fingerprint (docs/rebuild-architecture.md), with the
// WebSocket on top. Session.kt does the talking; this carries the messages.
package dev.projectcontrol.deck.link

import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.concurrent.TimeUnit
import javax.net.SocketFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.X509TrustManager
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

/** Trusts exactly one certificate: the one whose SHA-256 is the PC's fingerprint. */
class PinnedTrust(private val fingerprint: String) : X509TrustManager {
    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        val leaf = chain?.firstOrNull() ?: throw CertificateException("No certificate")
        if (encode64(sha256(leaf.encoded)) != fingerprint) {
            throw CertificateException("This isn't your PC")
        }
    }

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        throw CertificateException("The phone never accepts connections")

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

/** What the screen hears from a connection. */
sealed interface LinkUpdate {
    data class Heard(val event: Event) : LinkUpdate
    /** The connection ended or never started; `reason` is plain words. */
    data class Down(val reason: String) : LinkUpdate
}

/** The certificate at that address isn't the paired PC's. Another PC may have its old address. */
const val NOT_YOUR_PC = "This phone doesn't know the app on that PC. That's normal if you set it up again or use another PC. If you didn't, check this is your own Wi-Fi."

/**
 * One connection to the PC at `hosts` (tried in order) on `port`. Updates arrive on
 * OkHttp's thread; the screen moves them to its own. `routes`: which of the phone's networks
 * to go out by, in order (null: the one Android picks), so a Wi-Fi with no internet still
 * reaches the PC while Android sends everything else over mobile data.
 */
class Connection(
    private val hosts: List<String>,
    private val port: Int,
    private val fingerprint: String,
    start: Start,
    routes: List<SocketFactory?> = listOf(null),
    private val onUpdate: (LinkUpdate) -> Unit,
) {
    private val session = Session(start, fingerprint)
    private val trust = PinnedTrust(fingerprint)
    private val client: OkHttpClient = run {
        val tls = SSLContext.getInstance("TLS").apply { init(null, arrayOf(trust), null) }
        OkHttpClient.Builder()
            .sslSocketFactory(tls.socketFactory, trust)
            // The PC's address is an IP on the home network: the pinned certificate is
            // what proves it's the PC, not a name
            .hostnameVerifier { _, _ -> true }
            .connectTimeout(5, TimeUnit.SECONDS)
            // A PC that went to sleep or off the Wi-Fi is noticed in 8 to 16 seconds
            .pingInterval(8, TimeUnit.SECONDS)
            .build()
    }
    /** Every way to try: each address over the first route, then over the next. */
    private val ways: List<Pair<String, OkHttpClient>> = routes.flatMap { route ->
        val over = if (route == null) client else client.newBuilder().socketFactory(route).build()
        hosts.map { it to over }
    }
    @Volatile private var socket: WebSocket? = null
    @Volatile private var closed = false
    /** The address the PC answered at: the one to try first next time. */
    @Volatile var answered: String? = null
        private set
    /** Something answered with another certificate: said only when no other address is the PC. */
    @Volatile private var stranger = false

    fun open() = tryWay(0)

    /** Send a message the PC understands (the session's own come from it). */
    fun send(message: JsonObject): Boolean = socket?.send(message.toString()) ?: false

    fun close() {
        closed = true
        socket?.close(1000, null)
        client.dispatcher.executorService.shutdown()
    }

    private fun tryWay(index: Int) {
        if (closed) return
        val (host, over) = ways.getOrNull(index)
            ?: return onUpdate(LinkUpdate.Down(if (stranger) NOT_YOUR_PC else "Can't reach the PC. Check it's on and on the same Wi-Fi."))
        // An address that isn't one is skipped, never a crash
        val request = runCatching { Request.Builder().url("wss://$host:$port/").build() }.getOrNull() ?: return tryWay(index + 1)
        over.newWebSocket(request, object : WebSocketListener() {
            private var opened = false

            override fun onOpen(webSocket: WebSocket, response: Response) {
                opened = true
                answered = host
                socket = webSocket
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                val message = runCatching { Json.parseToJsonElement(text).jsonObject }.getOrNull() ?: return
                for (event in session.hear(message)) {
                    if (event is Event.Send) {
                        webSocket.send(event.message.toString())
                    } else {
                        // The PC said why and closes next: that close is no news, and "The PC
                        // app closed" over a used code was wrong (hand test, 23 Dec)
                        if (event is Event.Refused && !event.refusal.keepsLink) closed = true
                        onUpdate(LinkUpdate.Heard(event))
                    }
                }
            }

            override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
                webSocket.close(1000, null)
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                if (!closed) onUpdate(LinkUpdate.Down(PC_CLOSED))
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                if (closed) return
                when {
                    !opened -> {
                        if (t is javax.net.ssl.SSLHandshakeException || t.cause is CertificateException) stranger = true
                        tryWay(index + 1)
                    }
                    else -> onUpdate(LinkUpdate.Down(LOST_THE_PC))
                }
            }
        })
    }
}
