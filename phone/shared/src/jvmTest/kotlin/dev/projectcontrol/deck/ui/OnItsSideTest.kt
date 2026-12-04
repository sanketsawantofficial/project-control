package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class OnItsSideTest {
    @Test
    fun aPhoneOnItsSideGetsTheRail() {
        assertTrue(onItsSide(640, 336)) // a 360 × 640 phone, turned
        assertFalse(onItsSide(336, 640)) // upright
        assertFalse(onItsSide(1280, 776)) // a tablet on its side has room for the bar
    }

    @Test
    fun keysSitFiveAcrossOnItsSide() {
        assertEquals(5, sideColumns(KeySize.Medium))
        assertEquals(5, sideColumns(KeySize.Large))
        assertNull(sideColumns(KeySize.Small))
        assertNull(sideColumns(KeySize.List))
    }
}
