// The shared sizes (docs/design/tokens.json, plan 4.11): the same steps as the PC window's
// Theme (pc/app/ui/theme.slint) and the website (site/public/design.css).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** Corners: extra small for marks inside a control, small for chips and fields, medium for keys and cards, large for sheets and dialogs. */
object Radius {
    val xs = 4.dp
    val s = 10.dp
    val m = 16.dp
    val l = 20.dp
}

/** The three corners as shapes (plan 2.6), so a card never builds its own. */
object Shapes {
    val s = RoundedCornerShape(Radius.s)
    val m = RoundedCornerShape(Radius.m)
    val l = RoundedCornerShape(Radius.l)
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

/** Type: one scale for every word (plan 4.11). Bigger numbers (a timer, a level) stay as they are. */
object Type {
    val caption = 12.sp
    val label = 13.sp
    val body = 14.sp
    val bodyL = 16.sp
    val subtitle = 18.sp
    val titleS = 20.sp
    val title = 24.sp
    val titleL = 28.sp
    val display = 40.sp
}

/** Motion in milliseconds: quick for a press, calm for something that comes in. */
object Motion {
    const val QUICK = 120
    const val CALM = 200
}

// tokens: written by scripts/tokens.mjs from docs/design/tokens.json
/** The final design's sizes (hand-off, 19 December 2026). */
object Final {
    val radiusButton = 12.dp
    val radiusKey = 22.dp
    val radiusCard = 20.dp
    val radiusSheet = 28.dp
    val typeKey = 15.sp
    val typeHome = 34.sp
    val typeTimer = 64.sp
    val buttonMain = 56.dp
    val panic = 64.dp
    val target = 48.dp
    val keyGap = 10.dp
    const val PRESS = 80
    const val SLIDE = 150
    const val UNDO_MS = 10000L
    const val LONG_PRESS_MS = 400L
}
// tokens: end

/** The smallest tap target. */
val TapTarget = 44.dp

/**
 * Corners follow padding (owner, 12 Dec; plan 4.17): a box `gap` in from the edge of a
 * rounded box gets the outer corner minus the gap, so both curves run side by side.
 */
fun nested(outer: androidx.compose.ui.unit.Dp, gap: androidx.compose.ui.unit.Dp): RoundedCornerShape =
    RoundedCornerShape(maxOf(2.dp, outer - gap))
