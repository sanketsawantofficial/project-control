package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** The talk timer (final design, "Phone: talk timer"). */
class TalkScreenTest {
    @Test
    fun timeLeftThenOver() {
        assertEquals("20:00", talkWords(talkLeft(1200, 0)))
        assertEquals("0:05", talkWords(talkLeft(1200, 1195)))
        assertEquals("+1:10", talkWords(talkLeft(1200, 1270)))
    }

    @Test
    fun itBuzzesAtFiveMinutesLeftAndAtTheEndOnly() {
        assertTrue(talkBuzzes(1200, 899, 900), "5 minutes left")
        assertFalse(talkBuzzes(1200, 900, 901), "once")
        assertTrue(talkBuzzes(1200, 1199, 1200), "the end")
        assertFalse(talkBuzzes(1200, 100, 101))
        assertTrue(talkBuzzes(1200, 890, 905), "a late look still buzzes")
        assertFalse(talkBuzzes(300, 0, 1), "a 5-minute talk buzzes only at the end")
        assertTrue(talkBuzzes(300, 299, 300))
    }

    @Test
    fun slidesAMinuteAfterTheFirstMinute() {
        assertNull(slidesRate(3, 59))
        assertEquals("1.5", slidesRate(3, 120))
        assertEquals("1", slidesRate(2, 120))
        assertEquals("0", slidesRate(0, 300))
    }
}
