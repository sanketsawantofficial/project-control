package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** Feel and sound (final design, "Phone: feel and sound"). */
class FeelTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun theChoicesAreKeptAndStartAsDesigned() {
        val plain = decodeOptions(null)
        assertEquals(Tick.Light, plain.tick)
        assertFalse(plain.keySounds)
        assertTrue(plain.keysMove)
        assertEquals(HoldTime.Normal, plain.hold)
        val changed = plain.copy(tick = Tick.Strong, keySounds = true, keysMove = false, hold = HoldTime.Long)
        assertEquals(changed, decodeOptions(encodeOptions(changed)))
        assertEquals(Tick.Light, decodeOptions("tick=Loud").tick, "an unknown tick reads as the start")
        assertEquals(700, HoldTime.Long.ms)
        assertEquals(Final.LONG_PRESS_MS, HoldTime.Normal.ms)
    }

    @Test
    fun keySoundsWaitWhileTheMicIsOn() {
        val on = json("""{"obs": "connected", "micName": "Mic/Aux", "mic": "on"}""")
        val muted = json("""{"obs": "connected", "micName": "Mic/Aux", "mic": "muted"}""")
        assertFalse(keySoundNow(true, on), "the stream would hear them")
        assertTrue(keySoundNow(true, muted))
        assertTrue(keySoundNow(true, null), "no OBS, no mic to hear them")
        assertFalse(keySoundNow(false, muted))
    }

    @Test
    fun aTouchGivesTheTickAndSoundChosen() {
        var heard: Pair<Tick, Boolean>? = null
        Feel(Tick.Strong, true, true) { tick, sound -> heard = tick to sound }.touched()
        assertEquals(Tick.Strong to true, heard)
    }
}
