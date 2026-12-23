// Going live and Panic on the phone (plan 5.23): the check before going live with its
// countdown, and Panic's sheet with what it hid and what came back.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.ui.GoLive
import dev.projectcontrol.deck.ui.MicTest
import dev.projectcontrol.deck.ui.PanicItem
import dev.projectcontrol.deck.ui.failedItems
import dev.projectcontrol.deck.ui.hiddenStill
import dev.projectcontrol.deck.ui.mergePanicItems
import dev.projectcontrol.deck.ui.onAir
import dev.projectcontrol.deck.ui.readPanicItems
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

/** One line of the check before going live, as the PC sends it (pc/core/src/precheck.rs). */
data class CheckLine(val id: String, val ok: Boolean, val words: String, val fix: String?, val fixWords: String?)

fun readCheck(item: JsonElement): CheckLine? {
    val line = item as? JsonObject ?: return null
    fun text(name: String) = (line[name] as? JsonPrimitive)?.contentOrNull
    return CheckLine(
        id = text("id") ?: return null,
        ok = text("ok") == "true",
        words = text("words").orEmpty(),
        fix = text("fix"),
        fixWords = text("fixWords"),
    )
}

class LivePart(
    private val outbox: Outbox,
    private val pace: Pace,
    private val keep: PhoneKeep,
    /** The last key tapped was the vertical stream's. */
    private val vertical: () -> Boolean = { false },
) {
    /** The check before going live, open when a key that starts the stream found problems. */
    var checkOpen by mutableStateOf(false)
        private set
    /** What still stands between the person and going live. */
    var check: List<CheckLine> by mutableStateOf(emptyList())
        private set
    /** What passed, folded away under the problems. */
    var passed: List<String> by mutableStateOf(emptyList())
        private set
    var goLive: GoLive by mutableStateOf(GoLive.Checking)
        private set
    /** The check's mic test (flow review item 44): null until it runs. */
    var micTest: MicTest? by mutableStateOf(null)
        private set
    /** The countdown before going live, in seconds (0 is Off), kept on this phone. */
    var countdown: Int by mutableStateOf(keep.countdown)
        private set
    private val tick = Task { countDown() }
    /** OBS still hasn't said it's on air: say so, never a spinner forever. */
    private val slow = Task { if (goLive == GoLive.Starting) goLive = GoLive.Slow }

    fun chooseCountdown(seconds: Int) {
        countdown = seconds
        keep.countdown = seconds
    }

    /**
     * The person saw the check and goes live: after the countdown, if there is one. Only at
     * zero is OBS asked, so Cancel never has anything to take back.
     */
    fun goLiveAnyway() {
        if (countdown <= 0) return startStream()
        goLive = GoLive.Counting(countdown)
        pace.later(1000, tick)
    }

    private fun countDown() {
        val counting = goLive as? GoLive.Counting ?: return
        if (counting.left <= 1) return startStream()
        goLive = GoLive.Counting(counting.left - 1)
        pace.later(1000, tick)
    }

    fun cancelCountdown() {
        pace.cancel(tick)
        goLive = GoLive.Checking
    }

    private fun startStream() {
        goLive = GoLive.Starting
        pace.later(START_WAIT_MS, slow)
        val sent = outbox.send(ToPc.GoLive(vertical())) { ack ->
            // OBS said no: back to the check, with the reason as a toast
            val failed = (ack["ok"] as? JsonPrimitive)?.contentOrNull == "false"
            if (failed && (goLive == GoLive.Starting || goLive == GoLive.Slow)) goLive = GoLive.Checking
        }
        if (!sent) goLive = GoLive.Checking
    }

    /** Test my mic: the PC listens for 5 seconds and says how the mic sounded. Only
     *  levels are read on the PC; nothing is recorded. */
    fun testMic() {
        if (micTest == MicTest.Listening) return
        micTest = MicTest.Listening
        val sent = outbox.send(ToPc.MicTest, quiet = true) { ack ->
            val ok = (ack["ok"] as? JsonPrimitive)?.contentOrNull == "true"
            val words = (ack["toast"] as? JsonPrimitive)?.contentOrNull ?: (ack["text"] as? JsonPrimitive)?.contentOrNull
            if (micTest == MicTest.Listening) micTest = MicTest.Heard(ok, words ?: if (ok) "Your mic works." else "The mic test didn't work.")
        }
        if (!sent) micTest = MicTest.Heard(false, "The PC isn't connected.")
    }

    fun closeCheck() {
        micTest = null
        pace.cancel(tick)
        pace.cancel(slow)
        checkOpen = false
        check = emptyList()
        passed = emptyList()
        goLive = GoLive.Checking
    }

    /** An answer that carries the check: it opens with what still stands. */
    fun heardCheck(ack: JsonObject) {
        val lines = (ack["check"] as? JsonArray)?.mapNotNull { readCheck(it) } ?: return
        check = lines.filter { !it.ok }
        passed = (ack["passed"] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }
        checkOpen = true
    }

    /** On air only once OBS says the stream started: the check closes by itself. */
    fun heardState(state: JsonObject) {
        if ((goLive == GoLive.Starting || goLive == GoLive.Slow) && onAir(state, vertical())) closeCheck()
        // Undone from the PC, the panel or another phone: nothing is hidden, so nothing says it is
        val undo = (state["canUndo"] as? JsonPrimitive)?.booleanOrNull == true
        if (couldUndo && !undo) {
            if (panicItems != null) closePanic()
            stillHidden = emptyList()
        }
        couldUndo = undo
    }

    private var couldUndo = false

    /** Panic's sheet: open from the tap; `panicItems` is null until the PC answers. */
    var panicOpen by mutableStateOf(false)
        private set
    var panicItems: List<PanicItem>? by mutableStateOf(null)
        private set
    /** What Panic hid and nothing has brought back yet, kept once its sheet closes so a
     *  strip over the keys can say so (flow review item 45). Empty once all is back. */
    var stillHidden: List<PanicItem> by mutableStateOf(emptyList())
        private set
    /** Panic couldn't be sent: the sheet says so in red, with Try again (final design). */
    var panicUnreached by mutableStateOf(false)
        private set
    /** The PC's Settings say to ask "Hide the stream now?" first. */
    var panicAskFirst by mutableStateOf(false)
    var askingPanic by mutableStateOf(false)

    /** The Panic button: asks first only if the person turned that on. */
    fun panicTapped() {
        if (panicAskFirst) askingPanic = true else panic()
    }

    fun cancelPanic() {
        askingPanic = false
    }

    /** Panic: all of it, or (when Panic asks first) one part the PC names: mic, camera, scene, sound. */
    fun panic(only: String? = null) {
        askingPanic = false
        panicOpen = true
        panicItems = null
        panicUnreached = false
        stillHidden = emptyList()
        lastPanic = only
        val sent = outbox.send(ToPc.Panic(only)) { ack ->
            val items = readPanicItems(ack)
            if (items == null || items.isEmpty()) panicOpen = false else panicItems = items // an older PC: the toast says it
        }
        // Nothing was hidden: the sheet stays, says so in red, and offers it again
        if (!sent) panicUnreached = true
    }

    private var lastPanic: String? = null

    /** The unreached sheet's Try again: the same Panic as before. */
    fun panicResend() = panic(lastPanic)

    fun bringBack(item: Int) {
        outbox.send(ToPc.BringBack(item)) { ack ->
            if ((ack["ok"] as? JsonPrimitive)?.contentOrNull == "true") {
                panicItems = panicItems?.map { if (it.item == item) it.copy(back = true) else it }
                stillHidden = stillHidden.filter { it.item != item }
            }
        }
    }

    fun panicAgain() {
        val failed = failedItems(panicItems.orEmpty())
        if (failed.isEmpty()) return
        outbox.send(ToPc.PanicAgain(failed)) { ack ->
            val again = readPanicItems(ack) ?: return@send
            panicItems = panicItems?.let { mergePanicItems(it, again) }
        }
    }

    fun undoAll() {
        outbox.send(ToPc.Undo) { ack ->
            if ((ack["ok"] as? JsonPrimitive)?.contentOrNull == "true") {
                closePanic()
                stillHidden = emptyList()
            }
        }
    }

    /** Panic's sheet: the stream ends only after the bar filled (held), as OBS confirms. */
    fun endStream() = outbox.send(ToPc.Quick("end_stream"))

    fun closePanic() {
        panicItems?.let { stillHidden = hiddenStill(it) }
        panicOpen = false
        panicItems = null
        panicUnreached = false
    }

    /** The strip's Show: Panic's sheet again, with what's still hidden and its Bring back. */
    fun reopenPanic() {
        if (stillHidden.isEmpty()) return
        panicItems = stillHidden
        panicOpen = true
    }

    /** The link went: nothing is counting or waiting any more, back to the check, never a
     *  guess; Panic's answer can't come on a new link, so its sheet closes. */
    fun linkGone() {
        if (goLive != GoLive.Checking) goLive = GoLive.Checking
        // Panic sent but not answered: it may not have reached the PC, so the sheet says so
        if (panicOpen && panicItems == null) panicUnreached = true else closePanic()
        // A new link can't bring back what the old one hid, so the strip can't offer it
        stillHidden = emptyList()
    }
}

/** How long Going live waits for OBS before saying it's taking long. */
const val START_WAIT_MS = 20_000L
