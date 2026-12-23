// The phone's encrypted connection to its PC: TLS that trusts one certificate only, the
// PC's, checked by its SHA-256 fingerprint (docs/rebuild-architecture.md), with the
// WebSocket on top. Session.kt does the talking; this carries the messages.
package dev.projectcontrol.deck.link

import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.concurrent.TimeUnit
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

/**
 * One connection to the PC at `hosts` (tried in order) on `port`. Updates arrive on
 * OkHttp's thread; the screen moves them to its own.
 */
class Connection(
    private val hosts: List<String>,
    private val port: Int,
    private val fingerprint: String,
    start: Start,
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
            .pingInterval(15, TimeUnit.SECONDS)
            .build()
    }
    @Volatile private var socket: WebSocket? = null
    @Volatile private var closed = false

    fun open() = tryHost(0)

    /** Send a message the PC understands (the session's own come from it). */
    fun send(message: JsonObject): Boolean = socket?.send(message.toString()) ?: false

    fun close() {
        closed = true
        socket?.close(1000, null)
        client.dispatcher.executorService.shutdown()
    }

    private fun tryHost(index: Int) {
        val host = hosts.getOrNull(index) ?: return onUpdate(LinkUpdate.Down("Can't reach the PC. Check it's on and on the same Wi-Fi."))
        val request = Request.Builder().url("wss://$host:$port/").build()
        client.newWebSocket(request, object : WebSocketListener() {
            private var opened = false

            override fun onOpen(webSocket: WebSocket, response: Response) {
                opened = true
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
                if (!closed) onUpdate(LinkUpdate.Down("The PC app closed. Your stream carries on; this phone tries again by itself."))
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                if (closed) return
                when {
                    t is javax.net.ssl.SSLHandshakeException || t.cause is CertificateException ->
                        onUpdate(LinkUpdate.Down("This isn't your PC: its certificate doesn't match. Pair again."))
                    !opened -> tryHost(index + 1)
                    else -> onUpdate(LinkUpdate.Down("Lost the PC. Your stream carries on; this phone tries again by itself."))
                }
            }
        })
    }
}
