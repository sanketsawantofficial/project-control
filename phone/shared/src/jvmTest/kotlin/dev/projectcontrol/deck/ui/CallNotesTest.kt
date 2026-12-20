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
    fun markPutsTheCallsTimeOnALineOfItsOwn() {
        assertEquals("2:05 · ", markLine("", 125))
        assertEquals("Budget agreed\n2:05 · ", markLine("Budget agreed", 125))
        assertEquals("Budget agreed\n2:05 · ", markLine("Budget agreed\n", 125))
        assertEquals("1:02:05 · ", markLine("", 3725))
    }
}
