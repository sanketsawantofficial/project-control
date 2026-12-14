// The phone app's clock and timers on Android's main thread, and OBS's pictures as images.
package dev.projectcontrol.deck

import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import dev.projectcontrol.deck.phone.Pace
import dev.projectcontrol.deck.phone.Task

/** Each task waits under its own token, so it can be called off however often it was posted. */
class MainPace : Pace {
    private val main = Handler(Looper.getMainLooper())

    override fun now(): Long = SystemClock.elapsedRealtime()

    override fun later(ms: Long, task: Task) {
        main.postAtTime(Runnable { task.run() }, task, SystemClock.uptimeMillis() + ms)
    }

    override fun cancel(task: Task) {
        main.removeCallbacksAndMessages(task)
    }

    override fun cancelAll() {
        main.removeCallbacksAndMessages(null)
    }
}

/** A picture from OBS ("data:image/jpg;base64,…") as something Compose can draw, or null. */
fun decodePicture(data: String): ImageBitmap? = runCatching {
    val bytes = android.util.Base64.decode(data.substringAfter("base64,"), android.util.Base64.DEFAULT)
    android.graphics.BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
}.getOrNull()

/** This phone's own name ("Google Pixel 8"), as Android gives it. */
fun phoneName(): String =
    listOf(android.os.Build.MANUFACTURER, android.os.Build.MODEL).filter { it.isNotBlank() }.distinct().joinToString(" ").ifBlank { "Phone" }

/** A line in this phone's own log, with the time it happened. */
fun dev.projectcontrol.deck.ui.PhoneLog.step(what: String) {
    add(java.text.SimpleDateFormat("yyyy-MM-dd HH:mm:ss", java.util.Locale.ROOT).format(java.util.Date()), what)
}
