package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class SmallPhoneTest {
    @Test
    fun a360dpPhoneGetsThreeMediumKeysAcross() {
        val inside = 360 - 2 * 12 // the deck's margins
        assertEquals(2, columnsFor(inside, KeySize.Large))
        assertEquals(3, columnsFor(inside, KeySize.Medium))
        assertEquals(4, columnsFor(inside, KeySize.Small))
        assertEquals(1, columnsFor(inside, KeySize.List))
    }

    @Test
    fun keysAreNeverTooShort() {
        assertTrue(KeySize.Large.height >= 96 && KeySize.Medium.height >= 96)
        assertTrue(KeySize.Small.height >= 56 && KeySize.List.height >= 56)
    }
}
