package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

class TourTest {
    @Test
    fun threeCardsThenDone() {
        assertEquals(listOf("Try a key", "The bar", "Panic"), TOUR.map { it.first })
        assertEquals(1, nextTourStep(0))
        assertEquals(2, nextTourStep(1))
        assertNull(nextTourStep(2))
    }

    @Test
    fun everyCardSpeaksHindi() {
        assertTrue(translate(NO_KEYS_YET, Language.Hindi) != NO_KEYS_YET)
        for ((title, words) in TOUR) {
            assertTrue(translate(title, Language.Hindi) != title || title == "Panic", title)
            assertTrue(translate(words, Language.Hindi) != words, words)
        }
    }
}
