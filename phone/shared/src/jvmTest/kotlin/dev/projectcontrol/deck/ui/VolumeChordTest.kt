package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** Panic from both volume buttons (flow review item 43). */
class VolumeChordTest {
    @Test
    fun bothButtonsTogetherMakeOneChord() {
        val chord = VolumeChord()
        assertFalse(chord.pressed(up = true, at = 1_000))
        assertTrue(chord.pressed(up = false, at = 1_150))
        // Held: no second Panic, even if a button bounces
        assertFalse(chord.pressed(up = true, at = 1_300))
        chord.released(up = true)
        chord.released(up = false)
        assertFalse(chord.pressed(up = false, at = 5_000))
        assertTrue(chord.pressed(up = true, at = 5_100))
    }

    @Test
    fun oneButtonAloneOrTwoFarApartIsJustTheVolume() {
        val chord = VolumeChord()
        assertFalse(chord.pressed(up = true, at = 1_000))
        chord.released(up = true)
        assertFalse(chord.pressed(up = false, at = 1_100))
        chord.released(up = false)
        assertFalse(chord.pressed(up = true, at = 2_000))
        assertFalse(chord.pressed(up = false, at = 2_000 + VOLUME_CHORD_MS + 1))
    }

    @Test
    fun itIsOffUntilTurnedOnAndKeptOnThePhone() {
        assertFalse(PhoneOptions().volumePanic)
        assertFalse(decodeOptions(null).volumePanic)
        assertTrue(decodeOptions(encodeOptions(PhoneOptions(volumePanic = true))).volumePanic)
    }
}
