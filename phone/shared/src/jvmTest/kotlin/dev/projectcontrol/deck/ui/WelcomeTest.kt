package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class WelcomeTest {
    @Test
    fun threePromisesEachInHindiToo() {
        assertEquals(3, WELCOME.size)
        val words = WELCOME.map { it.second } + listOf("Your phone, a control deck for your PC", "Get started", "See a sample deck first", "Step 1 of 2: next, pair with your PC")
        for (line in words) assertTrue(translate(line, Language.Hindi) != line, line)
    }
}
