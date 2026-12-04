package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class BarTest {
    @Test
    fun panicIsLastOrFirstAsChosen() {
        val bar = listOf("Mic", "Clip", "Undo", "Panic")
        assertEquals(bar, barOrder(bar, panicLeft = false))
        assertEquals(listOf("Panic", "Undo", "Clip", "Mic"), barOrder(bar, panicLeft = true))
    }
}
