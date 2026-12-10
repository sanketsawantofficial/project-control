package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class KeyPressTest {
    private fun key(kind: String) = Key("k1", "Game", "", kind, needsObs = true, hold = false)

    @Test
    fun aTapSaysWhatItDoesAfter150msAndDidntWorkAfter2s() {
        val tap = KeyPress(key("scene"), at = 1000, before = "")
        assertNull(pressWords(tap, 1100, ""), "the first 150 ms keep OBS's state")
        assertEquals("Switching…", pressWords(tap, 1150, ""))
        assertEquals("Switching…", pressWords(tap, 2999, ""))
        assertEquals("Didn't work", pressWords(tap, 3000, ""))
        assertNull(pressWords(tap, 4000, ""), "after 3 s, what OBS confirms again")
        assertTrue(pressOver(tap, 4000, ""))
    }

    @Test
    fun obsSayingItChangedEndsTheWaitAtOnce() {
        val tap = KeyPress(key("scene"), at = 0, before = "")
        assertNull(pressWords(tap, 500, "Showing"))
        assertTrue(pressOver(tap, 500, "Showing"))
    }

    @Test
    fun aRefusedTapSaysDidntWorkForAMoment() {
        val tap = KeyPress(key("hide"), at = 0, before = "", answer = Answer.Failed, answeredAt = 300)
        assertEquals("Didn't work", pressWords(tap, 400, ""))
        assertNull(pressWords(tap, 300 + FAILED_FOR, ""))
        assertFalse(pressOver(tap, 400, ""))
    }

    @Test
    fun aDoneTapShowsOnlyWhatObsSays() {
        val tap = KeyPress(key("scene"), at = 0, before = "", answer = Answer.Done, answeredAt = 200)
        assertNull(pressWords(tap, 500, ""))
        assertTrue(pressOver(tap, 500, ""))
    }

    @Test
    fun theWordsFollowWhatTheKeyDoes() {
        assertEquals("Unmuting…", pendingWord(key("mute.toggle"), "Muted"))
        assertEquals("Muting…", pendingWord(key("mute.toggle"), "On"))
        assertEquals("Hiding…", pendingWord(key("hide"), ""))
        assertEquals("Showing…", pendingWord(key("show"), ""))
        assertEquals("Working…", pendingWord(key("hotkey"), ""))
    }
}

class FewerNotesTest {
    private fun key(kind: String) = dev.projectcontrol.deck.model.Key("k", "K", "", kind, needsObs = false, hold = false)

    @Test
    fun aKeyWithoutALightSaysDoneForAMomentThenStops() {
        val tap = KeyPress(key("replay.save"), at = 0, before = "", answer = Answer.Done, answeredAt = 200)
        assertEquals("Done", pressWords(tap, 300, ""))
        assertFalse(pressOver(tap, 300, ""))
        assertNull(pressWords(tap, 200 + DONE_FOR, ""))
        assertTrue(pressOver(tap, 200 + DONE_FOR, ""))
    }

    @Test
    fun aKeyWithALightWaitsForObsNeverForOurDone() {
        for (kind in listOf("scene", "mute.toggle", "record.toggle", "stream.start")) {
            val tap = KeyPress(key(kind), at = 0, before = "", answer = Answer.Done, answeredAt = 200)
            assertNull(pressWords(tap, 300, ""), kind)
        }
    }
}
