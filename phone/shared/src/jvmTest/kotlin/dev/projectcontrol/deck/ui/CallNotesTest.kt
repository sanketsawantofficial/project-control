package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** The tablet as a meeting console (final design, "Tablet: Meetings"). */
class CallNotesTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun theCallComesFromThePcsStateWithItsTime() {
        assertNull(callNow(json("""{"type":"state","now":100}""")), "no call program open")
        assertNull(callNow(null))
        val call = callNow(json("""{"type":"state","now":1000,"call":{"app":"Zoom","since":880}}"""))!!
        assertEquals(CallNow("Zoom", 880, 1000), call)
        assertEquals(120, callSeconds(call, 0), "two minutes when the PC said")
        assertEquals(125, callSeconds(call, 5), "and on by the tablet's own clock")
        assertEquals("2:05", streamTimeWords(callSeconds(call, 5)))
    }

    @Test
    fun theNextCallComesFromThePcsCalendar() {
        assertNull(nextCall(json("""{"type":"state","now":100}""")), "no calendar: no card")
        val call = nextCall(json("""{"type":"state","now":1000,"nextCall":{"title":"Design review","at":2500}}"""))!!
        assertEquals(NextCall("Design review", 2500, 1000), call)
        assertEquals("in 25 min", untilWords(call.at - call.pcNow))
        assertEquals("in 2 h 5 min", untilWords(7500))
        assertEquals("Starting now", untilWords(30))
        assertEquals("Starting now", untilWords(-120), "it began a moment ago")
        assertEquals("25 मिनट में", translate("in 25 min", Language.Hindi))
        assertEquals("2 घंटे 5 मिनट में", translate("in 2 h 5 min", Language.Hindi))
    }

    @Test
    fun markPutsTheCallsTimeOnALineOfItsOwn() {
        assertEquals("2:05 · ", markLine("", 125))
        assertEquals("Budget agreed\n2:05 · ", markLine("Budget agreed", 125))
        assertEquals("Budget agreed\n2:05 · ", markLine("Budget agreed\n", 125))
        assertEquals("1:02:05 · ", markLine("", 3725))
    }
}
