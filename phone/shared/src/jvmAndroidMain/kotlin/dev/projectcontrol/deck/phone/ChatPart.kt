// Chat on the phone (plan 5.23): the deck's Twitch, YouTube and Kick chats read by this
// phone, the last 100 lines together, what's pinned and hidden here, and any chat that
// stopped working, in plain words.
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
        val onLine: (ChatLine) -> Unit = { line -> pace.later(0) { chat = (chat + line).takeLast(100) } }
        val trouble: (String, String?) -> Unit = { source, words ->
            pace.later(0) { chatTrouble = if (words == null) chatTrouble - source else chatTrouble + (source to words) }
        }
        running = readers.start(twitch, youtube, kick, onLine, trouble)
    }

    /** OBS's state: when the stream ends, what was pinned and hidden here clears. */
    fun heardLive(live: Boolean) {
        if (wasLive && !live) {
            chatPinned = null
            chatHidden = emptyList()
        }
        wasLive = live
    }
}
