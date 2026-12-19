// The phone's own look before a PC shares one, or when the PC's look is a light one:
// Midnight, the default (final design, 19 December 2026), written by scripts/tokens.mjs from
// docs/design/tokens.json; the same values as the PC's pc/core/src/looks.rs.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.graphics.Color

object PhoneLook {
    val bg = Color(0xFF000000)
    val surface1 = Color(0xFF0F0F11)
    val surface2 = Color(0xFF17171A)
    val surface3 = Color(0xFF1D1D21)
    val line2 = Color(0xFF222226)
    val text = Color(0xFFF4F4F5)
    val text2 = Color(0xFFA9A9B1)
    val text3 = Color(0xFF8A8A92)
}

/** The Daylight look's surfaces and words, the PC's Daylight (looks.rs), in follow()'s order. */
object PhoneDay {
    val all = listOf(Color(0xFFF4F4F6), Color(0xFFFFFFFF), Color(0xFFFFFFFF), Color(0xFFE9E9EE), Color(0xFFD4D4DC), Color(0xFF141416), Color(0xFF4E4E57), Color(0xFF5F5F68))
    val bg: Color get() = all[0]
    /** The PC's Light status words (live, on) and soft lines for them */
    private val status = listOf(Color(0xFFB42A30), Color(0xFFF0C2C4), Color(0xFF1F7A4D), Color(0xFFB5DEC8))
    val liveText: Color get() = status[0]
    val liveLine: Color get() = status[1]
    val okText: Color get() = status[2]
    val okLine: Color get() = status[3]
    /** Amber for a problem to fix (flow review 33): the PC's Light warning words */
    val warnText = Color(0xFF8A5A00)
    val warnLine = Color(0xFFEAD6A6)
}
