package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue

class SampleTest {
    @Test
    fun theExampleKeysNeverWaitForObsAndHaveNames() {
        val keys = sampleKeys()
        assertEquals(9, keys.size)
        assertTrue(keys.none { it.needsObs || it.hold }, "an example key never says OBS is closed or asks to hold")
        assertEquals(keys.size, keys.map { it.id }.toSet().size)
        assertTrue(keys.all { it.label.isNotBlank() })
    }

    @Test
    fun theExampleDeckHasPanicAsEveryDeck() {
        assertTrue(sampleDeck().hasPanic)
        assertEquals(sampleKeys(), sampleDeck().pages.single().keys)
    }

    @Test
    fun skipForNowIsInHindi() {
        for (words in listOf("Skip for now", "A look around", SAMPLE_HINT, SAMPLE_TAPPED)) {
            assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }
}
