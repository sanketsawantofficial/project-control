package dev.projectcontrol.deck.ui

import androidx.compose.ui.unit.dp

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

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
    fun panicIsTwoSquaresLong() {
        // Two squares and the gap between them (owner, 12 Dec)
        assertEquals(112.dp, dockLength(52.dp, 2f))
        assertEquals(52.dp, dockLength(52.dp, 1f))
    }

    @Test
    fun dockSquaresShrinkToFitButNeverUnder44() {
        // Four buttons on a phone 328 dp wide inside its margins: the usual 52
        assertEquals(52, dockSquare(328, 4, 52))
        assertEquals(45, dockSquare(328, 6, 52))
    }

    @Test
    fun theDockNeverRunsPastTheScreenAndPanicAlwaysStays() {
        // Mic, Undo and Panic always; two pins and two tools as room allows
        for (room in listOf(328, 288, 336, 304)) {
            val (pins, tools) = dockFit(room, always = 3, pins = 2, tools = 2)
            val buttons = 3 + pins + tools
            val square = dockSquare(room, buttons, 52)
            assertTrue(16 + buttons * square + 8 * (buttons - 1) <= room, "room $room: $buttons buttons of $square")
            assertTrue(square >= 44)
        }
        // A 360 dp phone upright (328 inside): six fit, so one tool leaves first
        assertEquals(2 to 1, dockFit(328, always = 3, pins = 2, tools = 2))
        // A 320 dp phone (288 inside): five fit, both tools leave, the pins stay
        assertEquals(2 to 0, dockFit(288, always = 3, pins = 2, tools = 2))
        // Plenty of room: everything stays
        assertEquals(2 to 2, dockFit(600, always = 3, pins = 2, tools = 2))
    }
}
