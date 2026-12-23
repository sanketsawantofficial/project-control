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
        for (tile in listOf(Tile.Panic, Tile.Clip, Tile.MuteEverywhere, Tile.Mark, Tile.NextSong)) {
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
        // Android's notification question: never as a stream starts, over the keys and Panic
        assertTrue(calmToAsk(true, over))
        assertFalse(calmToAsk(true, live))
        assertFalse(calmToAsk(false, over))
        assertFalse(calmToAsk(true, over, touring = true), "the first look round comes first")
        assertFalse(calmToAsk(true, null), "the PC hasn't said yet")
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

    @Test
    fun theMicWidgetShowsOnlyWhatObsConfirmed() {
        val muted = state("""{"obs":"connected","micName":"Mic","mic":"muted"}""")
        assertEquals(MicWidgetLook("Mic muted", "Unmute"), micWidgetLook(true, muted))
        assertEquals(MicWidgetLook("Mic on", "Mute"), micWidgetLook(true, state("""{"obs":"connected","micName":"Mic","mic":"on"}""")))
        // No link, OBS closed or no mic: nothing to press, only Open
        assertEquals(MicWidgetLook("Not connected", null), micWidgetLook(false, muted))
        assertEquals(MicWidgetLook("OBS is closed", null), micWidgetLook(true, state("""{"obs":"closed"}""")))
        assertEquals(MicWidgetLook("No mic found in OBS", null), micWidgetLook(true, state("""{"obs":"connected"}""")))
    }

    @Test
    fun theFourKeysWidgetTakesTheFirstKeysThatShowOnWidgets() {
        fun key(id: String, kind: String = "scene", hold: Boolean = false, hideOn: List<String> = emptyList()) =
            dev.projectcontrol.deck.model.Key(id, id, "", kind, needsObs = true, hold = hold, hideOn = hideOn)
        val first = listOf(key("a"), key("held", "stream.stop", hold = true), key("bar", SLIDER_KIND), key("off", hideOn = listOf("widgets")))
        val second = listOf(key("b"), key("folder", "group"), key("c"), key("d"), key("e"))
        val deck = dev.projectcontrol.deck.model.Deck(
            "d1", "Streaming", emptyList(),
            listOf(dev.projectcontrol.deck.model.Page("p1", "Main", first), dev.projectcontrol.deck.model.Page("p2", "More", second)),
            emptyList(), hasPanic = true, usesObs = true,
        )
        // Page by page, never a held key, a bar, a folder or a key kept off Widgets; four at most
        assertEquals(listOf("a", "b", "c", "d"), widgetKeys(deck).map { it.id })
        assertTrue(widgetKeys(null).isEmpty())
    }

    @Test
    fun theHealthLineSaysTheStreamsOwnWarningFirst() {
        val live = state("""{"obs":"connected","live":true,"liveAny":true}""")
        assertEquals(HealthLine("Stream looks healthy", false), healthLine(true, live, emptyMap()))
        assertEquals(
            HealthLine("Dropping frames", true),
            healthLine(true, live, mapOf("stream_dropped" to "Dropping frames", "mic_guard" to "You're muted")),
        )
        assertEquals(HealthLine("Off air", false), healthLine(true, state("""{"obs":"connected","live":false}"""), emptyMap()))
        assertEquals(HealthLine("OBS is closed", false), healthLine(true, state("""{"obs":"closed"}"""), emptyMap()))
        assertEquals(HealthLine("Not connected", false), healthLine(false, live, mapOf("stream_dropped" to "x")), "never the last state it heard")
    }

    @Test
    fun theLiveWidgetsClockStartsWhenThePcSaysTheStreamDid() {
        val live = state("""{"obs":"connected","liveAny":true,"liveAnySince":1000}""")
        assertEquals(125L, widgetLiveSeconds(live, 1125))
        assertEquals(0L, widgetLiveSeconds(live, 900), "a phone clock behind the PC's never counts down")
        assertEquals(null, widgetLiveSeconds(state("""{"obs":"connected","liveAny":false,"liveAnySince":1000}"""), 1125))
    }

    /** With the app closed the link is closed too: widgets and tiles reach the PC on a tap, not only say Not connected. */
    @Test
    fun withAPcToReachWidgetsAndTilesStayUsable() {
        for (tile in listOf(Tile.Clip, Tile.MuteEverywhere, Tile.Mark, Tile.NextSong)) {
            assertEquals(TileLook(tile.words, TAP_REACHES, usable = true, on = false), tileLook(tile, false, false, null, paired = true))
        }
        assertEquals("Asks first", tileLook(Tile.Panic, false, false, null, paired = true).subtitle)
        assertTrue(widgetLook(false, null, paired = true).buttons)
        // The mic isn't known then: the button only ever mutes, so it can't open a mic by surprise
        val muted = Json.parseToJsonElement("""{"obs":"connected","micName":"Mic","mic":"muted"}""").jsonObject
        assertEquals("Mute", micWidgetLook(false, muted, paired = true).button)
    }
}
