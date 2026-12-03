package dev.projectcontrol.deck.chat

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class TwitchTest {
    @Test
    fun aChatLineIsReadWithItsNameAndColour() {
        val line = "@badge-info=;color=#1E90FF;display-name=Riya\\sK;emotes= :riya!riya@riya.tmi.twitch.tv PRIVMSG #chan :hello   there"
        assertEquals(ChatLine("Riya K", "hello there", "#1E90FF"), parseTwitchLine(line))
    }

    @Test
    fun meActionsAndNamesWithoutTags() {
        assertEquals(ChatLine("bob", "waves", ""), parseTwitchLine(":bob!bob@bob.tmi.twitch.tv PRIVMSG #chan :\u0001ACTION waves\u0001"))
    }

    @Test
    fun otherLinesAreNotChat() {
        assertNull(parseTwitchLine("PING :tmi.twitch.tv"))
        assertNull(parseTwitchLine(":tmi.twitch.tv 366 justinfan1 #chan :End of /NAMES list"))
        assertNull(parseTwitchLine("@color=red :x!x@x JOIN #chan"))
        assertEquals("", parseTwitchLine("@color=red;display-name=x :x!x@x PRIVMSG #c :hi")!!.color, "only #RRGGBB colours")
    }

    @Test
    fun channelNames() {
        assertEquals("riya_k", twitchChannel("https://www.twitch.tv/Riya_K"))
        assertEquals("riya", twitchChannel("#riya"))
        assertNull(twitchChannel("no spaces please"))
        assertNull(twitchChannel(""))
    }
}
