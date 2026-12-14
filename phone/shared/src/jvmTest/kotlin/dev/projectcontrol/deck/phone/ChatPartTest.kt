package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.chat.ChatLine
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** Chat on the phone (plan 5.23): readers started and stopped, lines and trouble in order. */
class ChatPartTest {
    private val pace = FakePace()
    private val link = FakeLink()
    private var onLine: (ChatLine) -> Unit = {}
    private var trouble: (String, String?) -> Unit = { _, _ -> }
    private val started = mutableListOf<Triple<String?, String?, String?>>()
    private var stopped = 0
    private val part = ChatPart(outboxOn(link), pace) { twitch, youtube, kick, line, problem ->
        started += Triple(twitch, youtube, kick)
        onLine = line
        trouble = problem
        listOf(ChatReader { stopped++ })
    }

    @Test
    fun followingTheSameChatsTwiceStartsThemOnce() {
        part.follow("streamer", null, null)
        part.follow("streamer", null, null)
        assertEquals(1, started.size)
        part.follow(null, null, null)
        assertEquals(1, stopped)
    }

    @Test
    fun linesArriveOnTheAppsThreadAndTroubleClearsWhenChatFlows() {
        part.follow("streamer", null, null)
        trouble("twitch", "Twitch chat stopped")
        pace.advance(1)
        assertEquals(mapOf("twitch" to "Twitch chat stopped"), part.chatTrouble)
        trouble("twitch", null)
        pace.advance(1)
        assertEquals(emptyMap<String, String>(), part.chatTrouble)
    }

    @Test
    fun pinsAndHiddenLinesClearWhenTheStreamEnds() {
        part.follow("streamer", null, null)
        val line = ChatLine("viewer", "hi", "#fff")
        part.heardLive(true)
        part.pinChat(line)
        part.hideChat(ChatLine("other", "spam", "#fff"))
        part.heardLive(false)
        assertNull(part.chatPinned)
        assertEquals(emptyList<ChatLine>(), part.chatHidden)
        part.markFromChat()
        assertEquals(listOf("mark"), link.types())
    }
}
