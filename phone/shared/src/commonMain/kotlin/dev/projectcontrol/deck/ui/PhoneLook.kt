// The phone's own look before a PC shares one, or when the PC's look is a light one:
// AMOLED Black, the default (owner, 10 December 2026), the same values as the PC's
// pc/core/src/looks.rs. tests/apps.test.mjs checks they agree.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.graphics.Color

object PhoneLook {
    val bg = Color(0xFF000000)
    val surface1 = Color(0xFF0F0F10)
    val surface2 = Color(0xFF161618)
    val surface3 = Color(0xFF1F1F22)
    val line2 = Color(0xFF2A2A2E)
    val text = Color(0xFFF5F5F7)
    val text2 = Color(0xFFA1A1A8)
    val text3 = Color(0xFF8E8E96)
}

/** The Light look's surfaces and words, the PC's Light (looks.rs, daylight), in follow()'s order. */
object PhoneDay {
    val all = listOf(Color(0xFFF2F2F7), Color(0xFFFFFFFF), Color(0xFFF0F0F5), Color(0xFFE5E5EA), Color(0xFFD4D4DC), Color(0xFF1C1C1E), Color(0xFF48484E), Color(0xFF66666C))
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
