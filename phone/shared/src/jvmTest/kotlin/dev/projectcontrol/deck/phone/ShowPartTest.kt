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
}
