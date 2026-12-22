package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** Reminders by the clock and focus held by a call (final design, "Focus, desk sign and reminders"). */
class ClockRemindersTest {
    @Test
    fun aTimeIsReadOnlyAsHoursAndMinutes() {
        assertEquals(15 * 60 + 30, parseClock("15:30"))
        assertEquals(9 * 60 + 5, parseClock("9:05"))
        assertEquals(9 * 60 + 5, parseClock(" 9.05 "))
        assertEquals(15 * 60 + 30, parseClock("3:30 PM"))
        assertEquals(15 * 60, parseClock("3pm"))
        assertEquals(0, parseClock("12 am"))
        assertNull(parseClock("13 pm"))
        assertNull(parseClock("3"))
        assertNull(parseClock("24:00"))
        assertNull(parseClock("9:5"))
        assertNull(parseClock("noon"))
        assertEquals("9:05", clockWords(545, twentyFour = true))
        assertEquals("9:05 AM", clockWords(545, twentyFour = false))
        assertEquals("12:00 AM", clockWords(0, twentyFour = false))
        assertEquals("12:15 PM", clockWords(12 * 60 + 15, twentyFour = false))
        assertEquals("3:30 PM", clockWords(15 * 60 + 30, twentyFour = false))
    }

    @Test
    fun remindersAreKeptInOrderAndOddLinesLeftOut() {
        val list = listOf(ClockReminder(900, "Water"), ClockReminder(600, "Stretch"))
        assertEquals(listOf(ClockReminder(600, "Stretch"), ClockReminder(900, "Water")), decodeClockReminders(encodeClockReminders(list)))
        assertEquals(listOf(ClockReminder(60, "")), decodeClockReminders("60|\nnope|x\n99999|late"))
    }

    @Test
    fun aReminderIsDueOnceAsTheClockReachesIt() {
        val list = listOf(ClockReminder(600, "Stretch"))
        assertEquals(list, remindersDue(list, 599, 600))
        assertTrue(remindersDue(list, 600, 600).isEmpty())
        assertTrue(remindersDue(list, -1, 600).isEmpty(), "not on the first look")
    }

    @Test
    fun aBreakIsNeverHeldByACall() {
        val rest = FocusRun(5, 0, isBreak = true)
        assertEquals(rest, focusForCall(rest, inCall = true, now = 1_000))
        val work = FocusRun(25, 0)
        val held = focusForCall(work, inCall = true, now = 60_000)
        assertEquals(24 * 60_000L, held.pausedLeft)
        val back = focusForCall(held, inCall = false, now = 10 * 60_000)
        assertEquals(24 * 60_000L, focusLeft(back, 10 * 60_000))
    }
}
