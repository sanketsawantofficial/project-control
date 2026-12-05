package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class QuickTest {
    private fun state(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    @Test
    fun tilesThatNeedThePcSayNotConnectedWithoutIt() {
        for (tile in listOf(Tile.Panic, Tile.Clip, Tile.MuteEverywhere)) {
            val look = tileLook(tile, connected = false, focusRunning = false, deskSign = null)
            assertEquals("Not connected", look.subtitle)
            assertFalse(look.usable)
            assertFalse(look.on, "never lit from an old guess")
            assertTrue(tileLook(tile, connected = true, focusRunning = false, deskSign = null).usable)
        }
        assertEquals("Asks first", tileLook(Tile.Panic, true, false, null).subtitle, "Panic never fires from the shade")
    }

    @Test
    fun focusAndTheDeskSignAreThePhonesOwn() {
        assertTrue(tileLook(Tile.Focus, connected = false, focusRunning = false, deskSign = null).usable)
        assertEquals("25 min", tileLook(Tile.Focus, false, false, null).subtitle)
        assertTrue(tileLook(Tile.Focus, false, true, null).on)
        assertEquals(TileLook("Desk sign", "Off", usable = true, on = false), tileLook(Tile.DeskSign, false, false, null))
        assertEquals(TileLook("Desk sign", "In a meeting", usable = true, on = true), tileLook(Tile.DeskSign, false, false, TILE_SIGN))
    }

    @Test
    fun theNoticeSaysOnlyWhatThePcConfirmed() {
        val live = state("""{"obs":"connected","live":"true","micName":"Mic","mic":"muted"}""")
        assertEquals("On air" to "Mic muted", liveNotice(true, live))
        assertEquals("Not connected" to "Trying to reach your PC", liveNotice(false, live), "a lost link never shows the old state")
        assertEquals("Mic Guard" to "You're talking, but your mic is muted", liveNotice(true, live, "You're talking, but your mic is muted"))
        assertEquals("Not connected" to "Trying to reach your PC", liveNotice(false, live, "old warning"))
        assertEquals("OBS is closed" to "Your phone is connected to your PC", liveNotice(true, state("""{"obs":"closed"}""")))
        assertEquals("Off air" to "Mic on", liveNotice(true, state("""{"obs":"connected","micName":"Mic","mic":"on"}""")))
        assertEquals("On air" to "No mic found in OBS", liveNotice(true, state("""{"obs":"connected","live":"true"}""")))
    }

    @Test
    fun muteOrUnmuteFollowsTheMicNotTheLineShown() {
        assertEquals(true, micMuted(state("""{"obs":"connected","micName":"Mic","mic":"muted"}""")))
        assertEquals(false, micMuted(state("""{"obs":"connected","micName":"Mic","mic":"on"}""")))
        assertEquals(null, micMuted(state("""{"obs":"connected"}""")), "no mic in OBS: no button")
        assertEquals(null, micMuted(state("""{"obs":"closed","micName":"Mic","mic":"on"}""")))
        assertEquals(null, micMuted(null))
    }

    @Test
    fun theBackgroundLinkLastsFromLiveToTheEnd() {
        val live = state("""{"obs":"connected","live":"true"}""")
        val over = state("""{"obs":"connected","live":"false"}""")
        assertTrue(startsBackgroundLink(true, live))
        assertFalse(startsBackgroundLink(true, over))
        assertFalse(startsBackgroundLink(false, live))
        assertTrue(endsBackgroundLink(true, over))
        assertFalse(endsBackgroundLink(false, over), "a lost link keeps trying")
        assertFalse(endsBackgroundLink(true, live))
    }

    @Test
    fun theWidgetSaysNotConnectedInsteadOfGuessing() {
        val live = state("""{"obs":"connected","stream":"live","live":true,"mic":"on","micName":"Mic"}""")
        val lost = widgetLook(false, live)
        assertEquals("Not connected", lost.title)
        assertFalse(lost.buttons, "no buttons the PC can't hear")
        val shown = widgetLook(true, live)
        assertEquals(liveNotice(true, live), shown.title to shown.line)
        assertTrue(shown.buttons)
        assertEquals("Mic Guard", widgetLook(true, live, "You're muted").title)
    }

    @Test
    fun theNoteFromLastTimeIsNeverFolded() {
        val passed = listOf("Your mic is on.", "Your note from last time: Charge the phone first", "Mic Guard is on.")
        assertEquals(listOf("Your note from last time: Charge the phone first"), notesIn(passed))
    }
}
