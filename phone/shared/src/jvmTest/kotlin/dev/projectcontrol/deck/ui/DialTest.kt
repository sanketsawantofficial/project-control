package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class DialTest {
    @Test
    fun aDragMovesInWholeSteps() {
        assertEquals(50, dialValue(50, 13f, DialStep.Normal.step)) // not a whole step yet
        assertEquals(55, dialValue(50, 14f, DialStep.Normal.step))
        assertEquals(40, dialValue(50, -28f, DialStep.Normal.step))
        assertEquals(51, dialValue(50, 14f, DialStep.Fine.step))
        assertEquals(70, dialValue(50, 28f, DialStep.Fast.step))
    }

    @Test
    fun theDialStopsAtTheEnds() {
        assertEquals(100, dialValue(95, 140f, DialStep.Fast.step))
        assertEquals(0, dialValue(5, -140f, DialStep.Fast.step))
    }
}
