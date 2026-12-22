// Battery and speed (module 55, final design): Best look, Balanced (which saves on a weak
// phone) or Saver, kept by their old names. Taps, Panic and the mic are never slowed. The
// phone's own "remove animations" setting always wins: no motion then.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.staticCompositionLocalOf

enum class Effects(val words: String) { Full("Best look"), Auto("Balanced"), Light("Saver") }

/** Whether keys move when pressed and GIFs play: never with reduced motion, never on
 *  Light or with the battery low, and on Auto only when the phone isn't a weak one. */
fun effectsOn(choice: Effects, weakPhone: Boolean, reducedMotion: Boolean, lowBattery: Boolean = false): Boolean = when {
    reducedMotion -> false
    lowBattery -> false
    choice == Effects.Full -> true
    choice == Effects.Light -> false
    else -> !weakPhone
}

/** Battery under 20% and not charging (final design): Saver until it charges. Unknown counts as fine. */
fun lowBattery(percent: Int?, charging: Boolean): Boolean = percent != null && percent < 20 && !charging

/** The battery is low now, so Battery and speed can say why Saver is on. */
val LocalLowBattery = staticCompositionLocalOf { false }

/** Effects on or off for everything drawn below it. */
val LocalEffects = staticCompositionLocalOf { true }

/** Show words: state words on keys (Settings › Look; the dock has its own choice). Off by
 *  default, the minimal look: icons, indicators and colour instead. */
val LocalShowWords = staticCompositionLocalOf { false }
