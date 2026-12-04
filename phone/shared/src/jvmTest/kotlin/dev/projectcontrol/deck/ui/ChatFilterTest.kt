package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.chat.ChatLine
import dev.projectcontrol.deck.chat.parseTwitchLine
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class ChatFilterTest {
    private val question = ChatLine("asha", "what game is this?", "")
    private val paid = ChatLine("ravi", "₹100 great stream", "", "youtube", paid = true)
    private val mention = ChatLine("neel", "hi @KrezLive how are you", "", "kick")
    private val plain = ChatLine("mo", "lol", "")
    private val lines = listOf(question, paid, mention, plain)
    private val names = listOf("krezlive")

    @Test
    fun eachFilterShowsItsOwnLines() {
        assertEquals(lines, shownChat(lines, ChatFilter.All, names, emptyList()))
        assertEquals(listOf(question), shownChat(lines, ChatFilter.Questions, names, emptyList()))
        assertEquals(listOf(paid), shownChat(lines, ChatFilter.Paid, names, emptyList()))
        assertEquals(listOf(mention), shownChat(lines, ChatFilter.Mentions, names, emptyList()))
    }

    @Test
    fun aMentionIsTheWholeName() {
        assertFalse(chatMatches(ChatLine("a", "@krezlivefan hey", ""), ChatFilter.Mentions, names))
        assertTrue(chatMatches(ChatLine("a", "@krezlive!", ""), ChatFilter.Mentions, names))
        assertFalse(chatMatches(ChatLine("a", "krezlive no at", ""), ChatFilter.Mentions, names))
    }

    @Test
    fun hiddenLinesStayHidden() {
        assertEquals(listOf(paid, mention, plain), shownChat(lines, ChatFilter.All, names, listOf(question)))
    }

    @Test
    fun mentionNamesComeFromTheDecksChats() {
        assertEquals(listOf("krez", "krezk", "KrezYT"), mentionNames("krez", "@KrezYT", "krezk"))
        assertEquals(emptyList(), mentionNames(null, null, null))
    }

    @Test
    fun tagsAreShort() {
        assertEquals(listOf("TW", "YT", "KK"), listOf("twitch", "youtube", "kick").map(::chatTag))
    }

    @Test
    fun twitchBitsArePaid() {
        val line = parseTwitchLine("@bits=100;display-name=Asha :asha!asha@asha.tmi.twitch.tv PRIVMSG #chan :Cheer100 nice")
        assertTrue(line!!.paid)
        assertFalse(parseTwitchLine(":bob!bob@bob.tmi.twitch.tv PRIVMSG #chan :hi")!!.paid)
    }
}
