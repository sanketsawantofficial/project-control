package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** Bar keys and the timer key on the deck (final design). */
class BarKeyTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun aDragSnapsToStepsOfFiveOrOneWhenFine() {
        // Half the key's height up from 40: 90
        assertEquals(90, barLevelAfter(40, upPx = 100f, heightPx = 200f, fine = false))
        // A little: the nearest 5
        assertEquals(45, barLevelAfter(40, upPx = 7f, heightPx = 200f, fine = false))
        // Fine control: steps of 1
        assertEquals(44, barLevelAfter(40, upPx = 7f, heightPx = 200f, fine = true))
        // Never past either end
        assertEquals(100, barLevelAfter(90, upPx = 500f, heightPx = 200f, fine = false))
        assertEquals(0, barLevelAfter(10, upPx = -500f, heightPx = 200f, fine = false))
    }

    @Test
    fun aStoppedTimerListsItsLengthsFirst() {
        val tea = Key("k1", "Tea", "", "countdown", needsObs = false, hold = false)
        val stopped = json("""{"keyWords": {"k1": {"text": "3:00", "tone": "neutral"}}}""")
        val running = json("""{"keyWords": {"k1": {"text": "2:41", "tone": "on"}}}""")
        assertTrue(timerToPick(tea, stopped))
        assertFalse(timerToPick(tea, running), "a tap stops a running timer")
        assertFalse(timerToPick(tea.copy(kind = "stopwatch"), stopped))
        assertEquals(3, timerMinutes(tea, stopped))
        assertNull(timerMinutes(tea, null))
        assertEquals(5, timerStart(3), "the nearest listed length")
        assertEquals(30, timerStart(30))
        assertEquals(listOf(5, 10, 15, 20, 30, 45, 60, 90, 120), TIMER_LENGTHS)
    }
}
