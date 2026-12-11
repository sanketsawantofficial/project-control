package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class ControlsTest {
    @Test
    fun aFingerPicksTheNearestStop() {
        assertEquals(0, stopAt(0f, 400f, 5))
        assertEquals(0, stopAt(49f, 400f, 5))
        assertEquals(1, stopAt(51f, 400f, 5))
        assertEquals(2, stopAt(200f, 400f, 5))
        assertEquals(4, stopAt(400f, 400f, 5))
    }

    @Test
    fun aFingerPastEitherEndKeepsTheEndStop() {
        assertEquals(0, stopAt(-30f, 400f, 5))
        assertEquals(4, stopAt(900f, 400f, 5))
        assertEquals(0, stopAt(10f, 0f, 5))
        assertEquals(0, stopAt(10f, 400f, 1))
    }
}
