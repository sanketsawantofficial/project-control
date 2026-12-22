package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.ui.Part
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** The show's timers (plan 5.23): focus, the desk sign that follows it, the plan, reminders. */
class ShowPartTest {
    private val pace = FakePace()
    private val link = FakeLink()
    private val keep = MemoryKeep()
    private val notes = mutableListOf<String>()
    private val part = ShowPart(outboxOn(link), pace, keep, { null }, { notes += it })

    @Test
    fun aFocusBlockEndsWithAQuietDoneAndTheSignSaysFree() {
        part.chooseSignFollows(true)
        assertTrue(keep.signFollows)
        part.startFocus(1)
        assertEquals("Focus", link.last().text("sign"))
        pace.advance(61_000)
        assertNull(part.focus)
        assertTrue(part.focusAsk)
        assertEquals("Free", link.last().text("sign"))
    }

    @Test
    fun aBreakJustEnds() {
        part.takeBreak()
        pace.advance(10 * 60_000)
        assertNull(part.focus)
        assertFalse(part.focusAsk)
    }

    @Test
    fun aReminderComesEveryFewMinutes() {
        part.chooseReminder(1)
        assertEquals(1, keep.reminder)
        pace.advance(61_000)
        assertTrue("Reminder" in notes)
    }

    @Test
    fun aChangedPlanIsKeptAndSentToThePc() {
        part.changePlan(listOf(Part("Intro", 5)))
        assertEquals(listOf("plan"), link.types())
        assertEquals(listOf(Part("Intro", 5)), part.plan)
        part.startPlan()
        assertEquals("plan_start", link.types().last())
    }

    @Test
    fun aCallOnThePcPausesFocusAndItComesBackAfter() {
        var state: kotlinx.serialization.json.JsonObject? = null
        val calls = ShowPart(outboxOn(link), pace, keep, { state }, { notes += it })
        calls.startFocus(25)
        pace.advance(5 * 60_000)
        state = kotlinx.serialization.json.Json.parseToJsonElement(
            """{"type":"state","call":{"app":"Teams","since":100},"now":100}""",
        ) as kotlinx.serialization.json.JsonObject
        pace.advance(1_000)
        assertTrue("Focus paused for the call" in notes)
        val left = dev.projectcontrol.deck.ui.focusLeft(calls.focus!!, pace.now())
        // A long call doesn't use up the focus block
        pace.advance(30 * 60_000)
        assertEquals(left, dev.projectcontrol.deck.ui.focusLeft(calls.focus!!, pace.now()))
        state = null
        pace.advance(1_000)
        assertTrue("Focus is back" in notes)
        assertNull(calls.focus!!.pausedLeft)
        assertTrue(dev.projectcontrol.deck.ui.focusLeft(calls.focus!!, pace.now()) in (left - 2_000)..left)
    }

    @Test
    fun aReminderByTheClockShowsOnThePhoneAtItsTime() {
        var minute = 9 * 60 + 58
        val clock = ShowPart(outboxOn(link), pace, keep, { null }, { notes += it }, minuteOfDay = { minute })
        clock.addClockReminder(10 * 60, "Stretch")
        clock.addClockReminder(10 * 60, "Stand up")
        assertEquals(listOf(dev.projectcontrol.deck.ui.ClockReminder(600, "Stand up")), clock.clockReminders)
        assertEquals("600|Stand up", keep.clockReminders)
        minute = 9 * 60 + 59
        pace.advance(60_000)
        assertFalse("Stand up" in notes)
        minute = 10 * 60
        pace.advance(60_000)
        assertEquals(1, notes.count { it == "Stand up" })
        // Once, not every tick of that minute
        pace.advance(1_000)
        assertEquals(1, notes.count { it == "Stand up" })
        // Kept for the next start, and gone once removed
        assertEquals(clock.clockReminders, dev.projectcontrol.deck.ui.decodeClockReminders(keep.clockReminders))
        clock.removeClockReminder(600)
        assertTrue(clock.clockReminders.isEmpty())
    }
}
