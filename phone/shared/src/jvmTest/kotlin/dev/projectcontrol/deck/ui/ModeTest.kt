package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** Modes on the phone (final design, "Phone: mode switched by itself"). */
class ModeTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun noModeBeforeThePcSaysOne() {
        assertNull(modeNow(null))
        assertNull(modeNow(json("""{"live": false}""")))
    }

    @Test
    fun aModeThatCameOnByItselfNamesWhyAndTheOneBefore() {
        val note = modeNow(json("""{"mode": {"name": "Meetings", "why": "Zoom came to the front", "before": "Streaming", "beforeId": "streaming", "serial": 3}}"""))!!
        assertEquals("Meetings mode", modeTitle(note))
        assertEquals("Stay on Streaming", stayWords(note))
        assertEquals("streaming", note.beforeId)
        assertEquals(3, note.serial)
    }

    @Test
    fun aCallWhileLiveOffersTheOtherModeAndKeepsThisOne() {
        // Final design: a call while live asks before switching away from Streaming
        val note = modeNow(json("""{"mode": {"name": "Streaming", "why": "You're live, so Streaming stays on", "before": "Meetings", "beforeId": "meetings", "serial": 4, "offer": true}}"""))!!
        assertEquals("Streaming mode", modeTitle(note))
        assertEquals("Switch to Meetings", stayWords(note))
        assertEquals("meetings", note.beforeId)
    }

    @Test
    fun withNoModeBeforeStayOnTurnsItOff() {
        val note = modeNow(json("""{"mode": {"name": "Work", "why": "It's 9 am", "before": "", "beforeId": "", "serial": 1}}"""))!!
        assertEquals("Turn it off", stayWords(note))
        val off = modeNow(json("""{"mode": {"name": "", "why": "", "before": "Work", "beforeId": "work", "serial": 2}}"""))!!
        assertEquals("No mode", modeTitle(off))
    }

    @Test
    fun theWordsAroundAModeAreInHindiButNotItsName() {
        assertEquals("Meetings मोड", translate("Meetings mode", Language.Hindi))
        assertEquals("Streaming पर रहें", translate("Stay on Streaming", Language.Hindi))
        assertEquals("Zoom सामने आया", translate("Zoom came to the front", Language.Hindi))
        assertEquals("9 am बज गए", translate("It's 9 am", Language.Hindi))
        assertEquals("टेस्ट मोड", translate("Test mode", Language.Hindi))
        assertEquals("कोई मोड नहीं", translate("No mode", Language.Hindi))
    }
}
