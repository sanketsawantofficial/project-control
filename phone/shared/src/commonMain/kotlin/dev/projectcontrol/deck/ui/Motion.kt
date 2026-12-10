// Motion (docs/design/ux-study.md, the motion plan): the same two durations and two
// curves as the PC window (pc/app/ui/theme.slint) and the website (site/public/design.css).
// Nothing moves with Effects › Light or the phone's own "remove animations" (LocalEffects).
package dev.projectcontrol.deck.ui

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf

object Motion {
    /** A colour change, and anything leaving. */
    const val QUICK = 120

    /** Something that moves in: a sheet, a dialog, a toast. */
    const val CALM = 200

    /** Arriving: fast at first, then a soft landing. */
    val arrive = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)

    /** Leaving: starts slowly and speeds away. */
    val leave = CubicBezierEasing(0.3f, 0f, 0.8f, 0.15f)
}

/**
 * The phone's Back button, for a sheet or panel that should close on Back instead of the
 * app leaving. Android gives the real one (androidApp's MainActivity); the tests a stand-in.
 */
val LocalBack = staticCompositionLocalOf<@Composable (enabled: Boolean, onBack: () -> Unit) -> Unit> { { _, _ -> } }
