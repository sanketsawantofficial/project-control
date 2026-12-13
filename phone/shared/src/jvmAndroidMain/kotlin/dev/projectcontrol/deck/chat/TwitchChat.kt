// Reads one Twitch channel's chat anonymously (a "justinfan" login, as Twitch allows) and
// keeps reconnecting while it is wanted.
package dev.projectcontrol.deck.chat

import java.util.concurrent.TimeUnit
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.random.Random
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

class TwitchChat(
    private val channel: String,
    private val onLine: (ChatLine) -> Unit,
    /** A plain-words note when Twitch can't be reached; null once it can. */
    private val onTrouble: (String?) -> Unit = {},
) {
    private val client = OkHttpClient.Builder().pingInterval(30, TimeUnit.SECONDS).build()
    @Volatile private var socket: WebSocket? = null
    @Volatile private var wanted = true
    @Volatile private var failed = 0
    private val work = chatWork()

    fun start() {
        val request = Request.Builder().url("wss://irc-ws.chat.twitch.tv:443").build()
        socket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                failed = 0
                onTrouble(null)
                webSocket.send("CAP REQ :twitch.tv/tags")
                webSocket.send("PASS SCHMOOPIIE") // Twitch's anonymous login
                webSocket.send("NICK justinfan${Random.nextInt(10000, 99999)}")
                webSocket.send("JOIN #$channel")
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                for (line in text.split("\r\n")) {
                    if (line.startsWith("PING")) webSocket.send("PONG" + line.substring(4)) else parseTwitchLine(line)?.let(onLine)
                }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                failed++
                if (failed >= TWITCH_TRIES) onTrouble(TWITCH_UNREACHABLE)
                again()
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) = again()
        })
    }

    private fun again() {
        if (!wanted) return
        work.launch {
            delay(5000)
            if (wanted) start()
        }
    }

    fun stop() {
        wanted = false
        work.cancel()
        socket?.close(1000, null)
        client.dispatcher.executorService.shutdown()
    }
}
