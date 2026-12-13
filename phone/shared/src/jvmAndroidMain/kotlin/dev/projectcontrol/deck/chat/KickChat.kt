// Reads one Kick channel's chat from Kick's public chat feed (no account), and keeps
// reconnecting while it is wanted. Kick can turn readers away; then chat simply stays empty.
package dev.projectcontrol.deck.chat

import java.util.concurrent.TimeUnit
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

private const val BROWSER = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"

class KickChat(
    private val channel: String,
    private val onLine: (ChatLine) -> Unit,
    /** A fixed chat server, for tests; normally the phone asks Kick which one (KICK_REALTIME). */
    private val socketUrl: String? = null,
    private val channelPage: String = KICK_CHANNEL_PAGE,
    private val realtime: String = KICK_REALTIME,
    /** A plain-words note when Kick's pages no longer read as expected; null once chat flows. */
    private val onTrouble: (String?) -> Unit = {},
) {
    private val client = OkHttpClient.Builder().readTimeout(0, TimeUnit.SECONDS).build()
    @Volatile private var socket: WebSocket? = null
    @Volatile private var wanted = true
    private val work = chatWork()
    @Volatile private var room: Long? = null
    @Volatile private var channelId: Long? = null
    /** The chat server to use; asked of Kick again after Kick turns the phone away. */
    @Volatile private var server: String? = null
    private val clientId = java.util.UUID.randomUUID().toString()

    fun start() {
        work.launch { connect() }
    }

    private fun connect() {
        if (!wanted) return
        if (room == null) {
            val page = runCatching {
                client.newCall(Request.Builder().url(channelPage + channel).header("User-Agent", BROWSER).header("Accept", "application/json").build())
                    .execute().use { if (it.isSuccessful) it.body?.string() else null }
            }.getOrNull()
            room = page?.let(::kickRoom)
            channelId = page?.let(::kickChannelId)
            // Plan 5.25: Kick turned the phone away, or its page no longer says where chat is
            if (room == null) onTrouble(if (page == null) KICK_TURNED_AWAY else KICK_CHANGED)
        }
        val room = room ?: return again(60_000)
        val address = socketUrl ?: server ?: askServer().also { server = it }
        socket = client.newWebSocket(Request.Builder().url(address).build(), object : WebSocketListener() {
            override fun onMessage(webSocket: WebSocket, text: String) {
                val event = runCatching { Json.parseToJsonElement(text) as? JsonObject }.getOrNull() ?: return
                val data = (event["data"] as? JsonPrimitive)?.contentOrNull.orEmpty()
                when ((event["event"] as? JsonPrimitive)?.contentOrNull) {
                    "pusher:connection_established" -> webSocket.send(
                        """{"event":"pusher:subscribe","data":{"auth":"","channel":"chatrooms.$room.v2"}}""",
                    )
                    "pusher:ping" -> webSocket.send("""{"event":"pusher:pong","data":{}}""")
                    // Kick moved its chat (a new key or server): ask Kick again, then reconnect
                    "pusher:error" -> {
                        server = null
                        webSocket.close(1000, null)
                    }
                    KICK_MESSAGE -> parseKick(data)?.let { onTrouble(null); onLine(it) }
                }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) = again(5000)

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) = again(5000)
        })
    }

    /** The chat server Kick's own page would use now; Kick's last known one if it can't say. */
    private fun askServer(): String {
        val id = channelId ?: return kickSocket()
        val answer = runCatching {
            val body = kickRealtimeAsk(clientId).toRequestBody("application/json".toMediaType())
            client.newCall(
                Request.Builder().url("$realtime$id/chat/connection").header("User-Agent", BROWSER)
                    .header("Accept", "application/json").post(body).build(),
            ).execute().use { if (it.isSuccessful) it.body?.string() else null }
        }.getOrNull()
        val (key, cluster) = answer?.let(::kickPusher) ?: return kickSocket()
        return kickSocket(key, cluster)
    }

    private fun again(ms: Long) {
        if (!wanted) return
        work.launch {
            delay(ms)
            connect()
        }
    }

    fun stop() {
        wanted = false
        work.cancel()
        socket?.close(1000, null)
        client.dispatcher.executorService.shutdown()
    }
}
