// Effects and battery (module 55): Full, Light, or Auto, which picks Light on a weak phone.
// The phone's own "remove animations" setting always wins: no motion then.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.staticCompositionLocalOf

enum class Effects(val words: String) { Auto("Auto"), Full("Full"), Light("Light") }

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
