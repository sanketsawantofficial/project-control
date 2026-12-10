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
