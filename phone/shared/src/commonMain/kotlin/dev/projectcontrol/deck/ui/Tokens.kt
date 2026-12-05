// The shared sizes (docs/design/system.md): the same steps as the PC window's Theme
// (pc/app/ui/theme.slint) and the website (site/public/design.css).
package dev.projectcontrol.deck.ui

import androidx.compose.ui.unit.dp

/** Corners: small for chips and fields, medium for keys and cards, large for sheets and dialogs. */
object Radius {
    val s = 10.dp
    val m = 14.dp
    val l = 18.dp
}

/** Spacing on a 4 dp grid. */
object Space {
    val x1 = 4.dp
    val x2 = 8.dp
    val x3 = 12.dp
    val x4 = 16.dp
    val x5 = 20.dp
    val x6 = 24.dp
    val x7 = 32.dp
    val x8 = 48.dp
}
