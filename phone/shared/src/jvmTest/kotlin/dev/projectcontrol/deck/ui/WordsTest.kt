package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class WordsTest {
    @Test
    fun englishIsAsWritten() {
        assertEquals("On air", translate("On air", Language.English))
    }

    @Test
    fun hindiKeepsThePersonsOwnWords() {
        assertEquals("ऑन एयर", translate("On air", Language.Hindi))
        assertEquals("ऑन एयर: Gaming", translate("On air: Gaming", Language.Hindi))
        assertEquals("ऑन एयर दबाए रखें", translate("On air Hold to use", Language.Hindi))
        assertEquals("3 चरण", translate("3 steps", Language.Hindi))
        assertEquals("My own words", translate("My own words", Language.Hindi))
        assertEquals(
            "आपका माइक 2 मिनट से शांत है। क्या वह लगा और चालू है?",
            translate("Your mic has been silent for 2 minutes. Is it plugged in and on?", Language.Hindi),
        )
    }

    @Test
    fun theMicGuardWarningIsInHindi() {
        assertEquals("आप बोल रहे हैं, पर आपका माइक म्यूट है", translate("You're talking, but your mic is muted", Language.Hindi))
    }

    @Test
    fun theWarningsButtonsAreInHindi() {
        for (words in listOf("Unmute", "Unmuting…", "Pause 10 min", "Mic Guard paused until", "Turn on now")) {
            kotlin.test.assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }

    @Test
    fun theBatteryWarningIsInHindi() {
        assertEquals("फ़ोन की बैटरी 15%: चार्जर लगाएँ", translate("Phone battery 15%: plug it in", Language.Hindi))
    }
}
