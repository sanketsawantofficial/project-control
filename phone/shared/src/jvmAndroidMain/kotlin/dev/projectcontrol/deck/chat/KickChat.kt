// Reads one Kick channel's chat from Kick's public chat feed (no account), and keeps
// reconnecting while it is wanted. Kick can turn readers away; then chat simply stays empty.
package dev.projectcontrol.deck.chat

import java.util.concurrent.TimeUnit
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

private const val BROWSER = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"

class KickChat(
    private val channel: String,
    private val onLine: (ChatLine) -> Unit,
    private val socketUrl: String = KICK_SOCKET,
    private val channelPage: String = KICK_CHANNEL_PAGE,
) {
    private val client = OkHttpClient.Builder().readTimeout(0, TimeUnit.SECONDS).build()
    @Volatile private var socket: WebSocket? = null
    @Volatile private var wanted = true
    @Volatile private var room: Long? = null

    fun start() {
        Thread({ connect() }, "kick-chat").apply { isDaemon = true }.start()
    }

    private fun connect() {
        if (!wanted) return
        if (room == null) {
            room = runCatching {
                client.newCall(Request.Builder().url(channelPage + channel).header("User-Agent", BROWSER).build())
                    .execute().use { if (it.isSuccessful) it.body?.string()?.let(::kickRoom) else null }
            }.getOrNull()
        }
        val room = room ?: return again(60_000)
        socket = client.newWebSocket(Request.Builder().url(socketUrl).build(), object : WebSocketListener() {
            override fun onMessage(webSocket: WebSocket, text: String) {
                val event = runCatching { Json.parseToJsonElement(text) as? JsonObject }.getOrNull() ?: return
                val data = (event["data"] as? JsonPrimitive)?.contentOrNull.orEmpty()
                when ((event["event"] as? JsonPrimitive)?.contentOrNull) {
                    "pusher:connection_established" -> webSocket.send(
                        """{"event":"pusher:subscribe","data":{"auth":"","channel":"chatrooms.$room.v2"}}""",
                    )
                    "pusher:ping" -> webSocket.send("""{"event":"pusher:pong","data":{}}""")
                    KICK_MESSAGE -> parseKick(data)?.let(onLine)
                }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) = again(5000)

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) = again(5000)
        })
    }

    private fun again(ms: Long) {
        if (!wanted) return
        Thread { Thread.sleep(ms); connect() }.apply { isDaemon = true }.start()
    }

    fun stop() {
        wanted = false
        socket?.close(1000, null)
        client.dispatcher.executorService.shutdown()
    }
}
