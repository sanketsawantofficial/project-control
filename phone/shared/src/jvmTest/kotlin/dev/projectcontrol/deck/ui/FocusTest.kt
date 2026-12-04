package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class FocusTest {
    @Test
    fun theRingEmptiesAsTheBlockRuns() {
        val run = FocusRun(25, startedAt = 0)
        assertEquals(1f, focusFraction(run, 0))
        assertEquals(0.5f, focusFraction(run, 750_000))
        assertEquals(0f, focusFraction(run, 2_000_000)) // never below empty
        assertEquals(60_000, focusLeft(run, 1_440_000))
    }

    @Test
    fun blocksAre25Or50MinutesWithA5MinuteBreak() {
        assertEquals(listOf(25, 50), FOCUS_BLOCKS)
        assertEquals(5, BREAK_MINUTES)
    }
}

class VoiceMeterTest {
    @kotlin.test.Test
    fun theMeterSaysInWordsHowLoudYouAre() {
        kotlin.test.assertEquals(0f, voiceFraction(null))
        kotlin.test.assertEquals(0f, voiceFraction(-80f))
        kotlin.test.assertEquals(1f, voiceFraction(0f))
        kotlin.test.assertEquals(0.5f, voiceFraction(-30f))
        kotlin.test.assertEquals("No sound", voiceWords(null))
        kotlin.test.assertEquals("Quiet", voiceWords(-50f))
        kotlin.test.assertEquals("Talking", voiceWords(-12f))
    }
}
