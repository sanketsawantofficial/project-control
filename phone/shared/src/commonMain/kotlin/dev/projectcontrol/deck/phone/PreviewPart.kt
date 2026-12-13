// What OBS shows, on the phone (plan 5.23): Preview's pictures about every 2 s while its
// page is open, the transition, and live numbers for number keys while one is on screen.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.ui.previewScene
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

class PreviewPart(
    private val outbox: Outbox,
    private val pace: Pace,
    /** OBS's state now, as the PC last sent it. */
    private val state: () -> JsonObject?,
    /** A picture from OBS ("data:image/jpg;base64,…") as something Compose can draw. */
    private val decodePicture: (String) -> ImageBitmap?,
    /** The window is on screen: pictures and numbers are asked for only then. */
    private val windowShown: () -> Boolean,
    /** The link is up. */
    private val linked: () -> Boolean,
    /** Look › Scene pictures on Preview. */
    private val scenePictures: () -> Boolean = { true },
) {
    /** The Preview page: open, and the last pictures OBS sent (scene name and image). */
    var previewOpen by mutableStateOf(false)
        private set
    var programPicture: Pair<String, ImageBitmap>? by mutableStateOf(null)
        private set
    var previewPicture: Pair<String, ImageBitmap>? by mutableStateOf(null)
        private set
    private var askedAt = 0L

    /** A picture about every 2 s, only while the page is open, never two asks at once. */
    private val pictureTick = object : Task {
        override fun run() {
            if (!previewOpen || !windowShown()) return
            if (!scenePictures()) { // Look › This phone: no pictures asked for
                pace.later(2000, this)
                return
            }
            val now = pace.now()
            if (now - askedAt > 5000) {
                askedAt = now
                val studio = previewScene(state()) != null
                askPicture("program") { if (studio) askPicture("preview") { askedAt = 0 } else askedAt = 0 }
            }
            pace.later(2000, this)
        }
    }

    private fun askPicture(which: String, then: () -> Unit) {
        val sent = outbox.send(ToPc.Picture(which), quiet = true) { ack ->
            val scene = (ack["scene"] as? JsonPrimitive)?.contentOrNull
            val image = (ack["image"] as? JsonPrimitive)?.contentOrNull?.let(decodePicture)
            val picture = if (scene != null && image != null) scene to image else null
            if (which == "program") programPicture = picture else previewPicture = picture
            then()
        }
        if (!sent) askedAt = 0
    }

    fun openPreview(open: Boolean) {
        previewOpen = open
        pace.cancel(pictureTick)
        if (open) {
            askedAt = 0
            pace.later(0, pictureTick)
        } else {
            programPicture = null
            previewPicture = null
        }
    }

    fun previewFirst(on: Boolean) {
        outbox.send(ToPc.PreviewFirst(on))
    }

    fun putInPreview(scene: String) {
        outbox.send(ToPc.PreviewScene(scene))
    }

    fun putOnAir() {
        outbox.send(ToPc.OnAir)
    }

    /** Preview's transition: OBS's own list; shown chosen once OBS says it changed. */
    fun chooseTransition(name: String) = outbox.send(ToPc.Transition(name))

    /** Live numbers for number keys, from OBS's stream status; asked about every 2 s
     *  only while a key showing one is on screen. Null until the PC answers. */
    var numbers: JsonObject? by mutableStateOf(null)
        private set
    private var wantNumbers = false
    private var numbersAskedAt = 0L
    private var numbersRunning = false

    private val numbersTick = object : Task {
        override fun run() {
            if (!wantNumbers || !linked() || !windowShown()) {
                numbersRunning = false
                return
            }
            val now = pace.now()
            if (now - numbersAskedAt > 5000) {
                numbersAskedAt = now
                val sent = outbox.send(ToPc.Numbers, quiet = true) { ack -> // answers never toast
                    numbers = ack["numbers"] as? JsonObject
                    numbersAskedAt = 0
                }
                if (!sent) numbersAskedAt = 0
            }
            pace.later(2000, this)
        }
    }

    fun wantNumbers(want: Boolean) {
        if (want == wantNumbers) return
        wantNumbers = want
        if (!want) numbers = null // a number is never shown stale
        keepNumbersComing()
    }

    fun keepNumbersComing() {
        if (!wantNumbers || numbersRunning || !linked() || !windowShown()) return
        numbersRunning = true
        numbersAskedAt = 0
        pace.later(0, numbersTick)
    }

    fun windowOpened() {
        if (previewOpen) {
            askedAt = 0
            pace.cancel(pictureTick)
            pace.later(0, pictureTick)
        }
        keepNumbersComing()
    }

    fun windowClosed() {
        pace.cancel(pictureTick)
        pace.cancel(numbersTick)
        numbersRunning = false
    }

    /** The link went: the screen still wants numbers, so they start again with the next state. */
    fun linkGone() {
        openPreview(false)
        numbersRunning = false
        numbers = null
    }
}
