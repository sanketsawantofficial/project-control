// Battery and speed (module 55, final design): Best look, Balanced (which saves on a weak
// phone) or Saver, kept by their old names. Taps, Panic and the mic are never slowed. The
// phone's own "remove animations" setting always wins: no motion then.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.staticCompositionLocalOf

enum class Effects(val words: String) { Full("Best look"), Auto("Balanced"), Light("Saver") }

/** Whether keys move when pressed: never with reduced motion, never on Light, and on
 *  Auto only when the phone isn't a weak one. */
fun effectsOn(choice: Effects, weakPhone: Boolean, reducedMotion: Boolean): Boolean = when {
    reducedMotion -> false
    choice == Effects.Full -> true
    choice == Effects.Light -> false
    else -> !weakPhone
}

/** Effects on or off for everything drawn below it. */
val LocalEffects = staticCompositionLocalOf { true }

/** Show words: state words on keys and words on the bar (Look › This phone). Off by
 *  default, the minimal look: icons, indicators and colour instead. */
val LocalShowWords = staticCompositionLocalOf { false }
