package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.chat.ChatLine
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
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

    @Test
    fun chatGoesOnToThePcOnlyWhileItShowsChatOnScreen() {
        part.follow("streamer", null, null)
        onLine(ChatLine("viewer", "hi", "#9147FF"))
        pace.advance(20_000)
        assertEquals(emptyList<String>(), link.types(), "nothing goes while the PC doesn't show chat")

        part.onPc = true
        pace.advance(1)
        assertEquals(listOf("chat"), link.types(), "the PC hears at once that this phone reads chat")
        onLine(ChatLine("viewer", "one", "#9147FF"))
        onLine(ChatLine("other", "two", "", platform = "kick", paid = true))
        pace.advance(100)
        assertEquals(1, link.types().size, "lines close together wait to go as one")
        pace.advance(500)
        val sent = link.sent.last()
        assertEquals("chat", (sent["type"] as JsonPrimitive).content)
        val lines = sent.getValue("lines").jsonArray.map { it.jsonObject }
        assertEquals(listOf("one", "two"), lines.map { it.getValue("text").jsonPrimitive.content })
        assertEquals("kick", lines[1].getValue("platform").jsonPrimitive.content)
        assertEquals(true, lines[1].getValue("paid").jsonPrimitive.boolean)

        pace.advance(15_000)
        assertEquals(3, link.types().size, "with nothing new it still says chat is being read")
        assertEquals(0, link.sent.last().getValue("lines").jsonArray.size)

        part.onPc = false
        pace.advance(60_000)
        assertEquals(3, link.types().size)
    }

    @Test
    fun troubleReachesThePcAndStopsWhenChatDoes() {
        part.onPc = true
        pace.advance(20_000)
        assertEquals(emptyList<String>(), link.types(), "with no chat to read, nothing goes")
        part.follow("streamer", null, null)
        pace.advance(1)
        trouble("twitch", "Twitch chat stopped")
        pace.advance(600)
        assertEquals("Twitch chat stopped", link.sent.last().getValue("trouble").jsonObject.getValue("twitch").jsonPrimitive.content)
        val count = link.types().size
        part.follow(null, null, null)
        pace.advance(60_000)
        assertEquals(count, link.types().size, "a phone that stops reading chat stops saying it reads it")
    }
}
