package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Plan 6.74: the phone keeps a short log of its own steps. */
class PhoneLogTest {
    @Test
    fun keepsTheNewestLinesOldestFirst() {
        val log = PhoneLog(most = 2)
        log.add("21:00:00", "Connecting")
        log.add("21:00:01", "Connected")
        log.add("21:05:00", "Link dropped\nmore")
        val text = log.text("App", "1.0")
        assertTrue(text.startsWith("App 1.0, this phone's log"))
        assertEquals(listOf("21:00:01  Connected", "21:05:00  Link dropped"), text.lines().drop(2).filter { it.isNotBlank() })
    }
}
