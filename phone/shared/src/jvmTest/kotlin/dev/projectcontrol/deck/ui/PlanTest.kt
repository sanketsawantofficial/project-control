package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class PlanTest {
    private val plan = listOf(Part("Intro", 2, "Starting soon"), Part("Game", 30, "Gameplay"), Part("Chat", 10))

    @Test
    fun timeLeftCountsDownThenOver() {
        val run = PlanRun(0, startedAt = 1_000)
        assertEquals(120_000, partLeft(plan, run, 1_000))
        assertEquals(60_000, partLeft(plan, run, 61_000))
        assertEquals(-5_000, partLeft(plan, run, 126_000))
        assertEquals("2:00", leftWords(120_000))
        assertEquals("0:01", leftWords(400)) // never 0:00 while time is left
        assertEquals("Over by 0:05", leftWords(-5_000))
    }

    @Test
    fun cuesBuzzOnceAtOneMinuteAndAtZero() {
        assertEquals(Cue.OneMinute, cueBetween(61_000, 60_000))
        assertNull(cueBetween(60_000, 59_000))
        assertEquals(Cue.TimeUp, cueBetween(500, -500))
        assertNull(cueBetween(-500, -1_500))
        assertEquals(Cue.TimeUp, cueBetween(90_000, -1_000)) // a late look still says time's up
    }

    @Test
    fun theReminderBuzzesEveryFewMinutes() {
        assertFalse(reminderBetween(0, 0, 0, 3_600_000)) // Off
        assertFalse(reminderBetween(0, 15, 0, 899_000))
        assertTrue(reminderBetween(0, 15, 899_000, 900_000))
        assertFalse(reminderBetween(0, 15, 900_000, 901_000))
    }

    @Test
    fun thePlanIsKeptAndReadBack() {
        assertEquals(plan, decodePlan(encodePlan(plan)))
        assertEquals(emptyList(), decodePlan("nonsense"))
        assertEquals(listOf(Part("", 240)), decodePlan("""[{"minutes":9999}]"""))
    }

    @Test
    fun breakFindsTheBrbSceneByItsName() {
        kotlin.test.assertEquals("BRB", breakScene(listOf("Main", "BRB", "Ending")))
        kotlin.test.assertEquals("Be right back", breakScene(listOf("Main", "Be right back")))
        kotlin.test.assertEquals("Coffee break", breakScene(listOf("Coffee break")))
        kotlin.test.assertNull(breakScene(listOf("Main", "Breakfast cam")), "a whole word only")
        kotlin.test.assertNull(breakScene(emptyList()))
    }
}
