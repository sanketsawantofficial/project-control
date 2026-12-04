// The one controller for the whole app: the window, the notification while live and the
// Quick Settings tiles all share one link to the PC (module 53).
package dev.projectcontrol.deck

import android.app.Application
import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator

class DeckApp : Application() {
    val phone: PhoneController by lazy { PhoneController(PairingStore(this), PcFinder(this), ::buzz) }

    /** The window is on screen. While it isn't, the link stays only for the live notification. */
    var windowShown = false

    /** Asked for notifications once this run (Android 13 and newer). */
    var askedNotifications = false

    /** Mic Guard's buzz: the PC never makes a sound (CLAUDE.md). Works with the window closed. */
    @Suppress("DEPRECATION")
    private fun buzz() {
        val vibrator = getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator ?: return
        if (Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(VibrationEffect.createWaveform(longArrayOf(0, 300, 150, 300), -1))
        } else {
            vibrator.vibrate(longArrayOf(0, 300, 150, 300), -1)
        }
    }
}

/** The app's one controller, from any part of it. */
val Context.deck: DeckApp get() = applicationContext as DeckApp
