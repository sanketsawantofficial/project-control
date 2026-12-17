// Chat on the phone (plan 5.23): the deck's Twitch, YouTube and Kick chats read by this
// phone, the last 100 lines together, what's pinned and hidden here, and any chat that
// stopped working, in plain words. When the PC shows chat on screen (plan 7.4), new lines
// go on to it too, so a streamer with one screen reads chat over their game.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.chat.ChatLine
import dev.projectcontrol.deck.chat.KickChat
import dev.projectcontrol.deck.chat.TwitchChat
import dev.projectcontrol.deck.chat.YouTubeChat
import dev.projectcontrol.deck.chat.youtubeTarget
import dev.projectcontrol.deck.link.ToPc
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive

/** Something that reads a chat until it's stopped. */
fun interface ChatReader {
    fun stop()
}

/** Starts a reader for each of the deck's chats; the phone's own readers unless a test
 *  gives others. [onLine] and [trouble] may be called from any thread. */
fun interface ChatReaders {
    fun start(twitch: String?, youtube: String?, kick: String?, onLine: (ChatLine) -> Unit, trouble: (String, String?) -> Unit): List<ChatReader>
}

/** The phone's own: chat goes from those sites to this phone only. */
val siteReaders = ChatReaders { twitch, youtube, kick, onLine, trouble ->
    val started = mutableListOf<ChatReader>()
    twitch?.let { channel ->
        val reader = TwitchChat(channel, onLine, { words -> trouble("twitch", words) })
        reader.start()
        started += ChatReader { reader.stop() }
    }
    youtube?.let { youtubeTarget(it) }?.let { target ->
        val reader = YouTubeChat(target, onLine, onTrouble = { words -> trouble("youtube", words) })
        reader.start()
        started += ChatReader { reader.stop() }
    }
    kick?.let { channel ->
        val reader = KickChat(channel, onLine, onTrouble = { words -> trouble("kick", words) })
        reader.start()
        started += ChatReader { reader.stop() }
    }
    started
}

class ChatPart(
    private val outbox: Outbox,
    private val pace: Pace,
    private val readers: ChatReaders = siteReaders,
) {
    var chat: List<ChatLine> by mutableStateOf(emptyList())
        private set
    /** Each chat source that has stopped working, with its plain-words note (plan 5.25). */
    var chatTrouble: Map<String, String> by mutableStateOf(emptyMap())
        private set
    /** Chat pinned and hidden on this phone only; both clear when the stream ends. */
    var chatPinned: ChatLine? by mutableStateOf(null)
        private set
    var chatHidden: List<ChatLine> by mutableStateOf(emptyList())
        private set
    private var running: List<ChatReader> = emptyList()
    /** Lines read since the PC last had them. */
    private var forPc: List<ChatLine> = emptyList()
    private val sendToPc = Task { passOn() }
    private var sendWaiting = false
    private var sendAt = 0L

    /** The PC shows chat on screen: pass lines on to it while this phone reads chat. */
    var onPc: Boolean = false
        set(value) {
            if (field == value) return
            field = value
            forPc = emptyList()
            pace.cancel(sendToPc)
            sendWaiting = false
            if (value && running.isNotEmpty()) soon(0)
        }

    /** Send what's waiting after [ms], unless a send already goes by then: lines that
     *  keep coming still go every [BATCH_MS]. */
    private fun soon(ms: Long) {
        val at = pace.now() + ms
        if (sendWaiting && sendAt <= at) return
        pace.cancel(sendToPc)
        sendWaiting = true
        sendAt = at
        pace.later(ms, sendToPc)
    }

    /** Pass new lines and any trouble to the PC; with nothing new, the message only says
     *  this phone still reads chat. The next one goes at the latest after [STILL_HERE_MS]. */
    private fun passOn() {
        sendWaiting = false
        if (!onPc || running.isEmpty()) return
        val lines = forPc.takeLast(PC_BATCH).map { line ->
            mapOf<String, JsonElement>(
                "name" to JsonPrimitive(line.name),
                "text" to JsonPrimitive(line.text),
                "color" to JsonPrimitive(line.color),
                "platform" to JsonPrimitive(line.platform),
                "paid" to JsonPrimitive(line.paid),
            )
        }
        forPc = emptyList()
        outbox.sendQuietly(ToPc.Chat(lines, chatTrouble))
        soon(STILL_HERE_MS)
    }
    private var following: Triple<String?, String?, String?>? = null
    private var wasLive = false

    fun pinChat(line: ChatLine?) {
        chatPinned = line
    }

    fun hideChat(line: ChatLine) {
        chatHidden = chatHidden + line
        if (chatPinned == line) chatPinned = null
    }

    fun undoHideChat() {
        chatHidden = chatHidden.dropLast(1)
    }

    /** Mark the moment from chat: a mark in After the stream (and a chapter, when OBS records one). */
    fun markFromChat() = outbox.send(ToPc.Mark)

    /** Follow the deck's Twitch, YouTube and Kick chats; all null stops reading. */
    fun follow(twitch: String?, youtube: String?, kick: String?) {
        val wanted = Triple(twitch, youtube, kick)
        if (wanted == following) return
        running.forEach { it.stop() }
        following = wanted
        chat = emptyList()
        chatTrouble = emptyMap()
        forPc = emptyList()
        pace.cancel(sendToPc)
        sendWaiting = false
        val onLine: (ChatLine) -> Unit = { line ->
            pace.later(0) {
                chat = (chat + line).takeLast(100)
                if (onPc) {
                    forPc = (forPc + line).takeLast(PC_BATCH)
                    soon(BATCH_MS)
                }
            }
        }
        val trouble: (String, String?) -> Unit = { source, words ->
            pace.later(0) {
                val before = chatTrouble
                chatTrouble = if (words == null) chatTrouble - source else chatTrouble + (source to words)
                if (onPc && before != chatTrouble) soon(BATCH_MS)
            }
        }
        running = if (twitch == null && youtube == null && kick == null) emptyList() else readers.start(twitch, youtube, kick, onLine, trouble)
        if (onPc && running.isNotEmpty()) soon(0)
    }

    /** OBS's state: when the stream ends, what was pinned and hidden here clears. */
    fun heardLive(live: Boolean) {
        if (wasLive && !live) {
            chatPinned = null
            chatHidden = emptyList()
        }
        wasLive = live
    }

    private companion object {
        /** Lines that come close together go to the PC as one message. */
        const val BATCH_MS = 500L
        /** With no new lines, the PC still hears this often that chat is being read. */
        const val STILL_HERE_MS = 15_000L
        /** The PC keeps the last 60 lines; more in one message would only be dropped. */
        const val PC_BATCH = 60
    }
}
