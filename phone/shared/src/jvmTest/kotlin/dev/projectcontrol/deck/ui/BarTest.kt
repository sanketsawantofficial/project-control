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

    @Test
    fun dockToolsKeepTheirOrderAndStopAtTwo() {
        var options = PhoneOptions()
        options = toggleDockTool(options, "levels")
        options = toggleDockTool(options, "sounds")
        assertEquals(listOf("sounds", "levels"), options.dockTools)
        // A third waits until one comes off; an unknown one never goes in
        assertEquals(options, toggleDockTool(options, "chat"))
        assertEquals(options, toggleDockTool(options, "website"))
        assertEquals(listOf("levels"), toggleDockTool(options, "sounds").dockTools)
    }

    @Test
    fun dockToolsAreKeptOnThePhone() {
        val options = PhoneOptions(dockTools = listOf("sounds", "plan"))
        assertEquals(options, decodeOptions(encodeOptions(options)))
        assertEquals(emptyList(), decodeOptions("dock=web+run").dockTools)
        assertEquals(listOf("chat", "plan"), decodeOptions("dock=plan+chat+levels").dockTools)
    }

    @Test
    fun dockSquaresShrinkToFitButNeverUnder44() {
        // Four buttons on a phone 328 dp wide inside its margins: the usual 52
        assertEquals(52, dockSquare(328, 4, 52))
        // Seven (mic, two keys, two tools, Undo, Panic): smaller, still a tap target
        assertEquals(44, dockSquare(328, 7, 52))
        assertEquals(45, dockSquare(328, 6, 52))
    }
}
