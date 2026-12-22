// The deck's state on the phone (plan 5.23): the deck and OBS's state as the PC sends them,
// taps and what keys say while they wait, the top line's notes, and Mic Guard's warnings.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.PTT_DOWN
import dev.projectcontrol.deck.model.PTT_UP
import dev.projectcontrol.deck.model.keyState
import dev.projectcontrol.deck.ui.Answer
import dev.projectcontrol.deck.ui.KeyPress
import dev.projectcontrol.deck.ui.NOTE_FOR
import dev.projectcontrol.deck.ui.pressOver
import dev.projectcontrol.deck.ui.pressWords
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

class DeckPart(
    private val outbox: Outbox,
    private val pace: Pace,
    /** A short buzz when Mic Guard warns: the PC never makes a sound (CLAUDE.md). */
    private val buzz: () -> Unit = {},
) {
    var deck: Deck? by mutableStateOf(null)
    var state: JsonObject? by mutableStateOf(null)
    var toast: String? by mutableStateOf(null)
    /** The last note that may wait while live (Look › Hold pop-ups while live): a PC's
     *  answer that says it worked, never Panic's or Undo's, never a failure. */
    var holdableToast: String? by mutableStateOf(null)
        private set
    var alerts: Map<String, String> by mutableStateOf(emptyMap())
        private set
    /** Mic Guard's call program and the voice level, beside its alert. */
    var guardApp: String? by mutableStateOf(null)
        private set
    var voiceDb: Float? by mutableStateOf(null)
        private set
    /** What keys say while their taps wait for OBS, by key id (Switching…, Didn't work). */
    var keyWords: Map<String, String> by mutableStateOf(emptyMap())
        private set
    /** The last key tapped was the vertical stream's: the check goes live with that one. */
    var lastTapVertical = false
        private set

    private val presses = mutableMapOf<String, KeyPress>()
    private val clearNote = Task { toast = null }
    private val pressTick = object : Task {
        override fun run() {
            refreshPresses()
            if (presses.isNotEmpty()) pace.later(50, this)
        }
    }

    /** A note (plan 5.5): it shows in the deck's top line for 4 s, then goes by itself. */
    fun note(words: String?) {
        toast = words
        pace.cancel(clearNote)
        if (words != null) pace.later(NOTE_FOR, clearNote)
    }

    /** The PC's answer, once its sender had it: a tap that worked shows on the key instead. */
    fun showAnswer(ack: Outbox.Ack) {
        if (ack.tap && ack.worked) return
        holdableToast = if (ack.worked && !ack.safety) ack.said else null
        note(ack.said)
    }

    /** A tap, or with `slot` a long press ("long_press") or two taps ("double_tap"). */
    fun press(key: Key, slot: String? = null) {
        val current = deck ?: return
        lastTapVertical = key.kind.startsWith("vertical.")
        val tapped = KeyPress(key, pace.now(), keyState(key, state).first)
        val talk = when (slot) {
            PTT_DOWN -> "down"
            PTT_UP -> "up"
            else -> null
        }
        val sent = outbox.send(ToPc.Press(current.id, key.id, slot, talk)) { ack ->
            val ok = (ack["ok"] as? JsonPrimitive)?.booleanOrNull != false
            // Touch to the PC's answer, which waits for OBS: for the test report
            if (ok) outbox.tapTimes.answered(pace.now() - tapped.at)
            if (presses[key.id] !== tapped) return@send // a newer tap took over
            presses[key.id] = tapped.copy(answer = if (ok) Answer.Done else Answer.Failed, answeredAt = pace.now())
            refreshPresses()
        }
        if (!sent) return
        presses[key.id] = tapped
        pace.cancel(pressTick)
        pace.later(0, pressTick)
    }

    fun refreshPresses() {
        val now = pace.now()
        val words = mutableMapOf<String, String>()
        for ((id, tap) in presses.toList()) {
            val current = keyState(tap.key, state).first
            if (pressOver(tap, now, current)) {
                presses.remove(id)
            } else {
                pressWords(tap, now, current)?.let { words[id] = it }
            }
        }
        if (words != keyWords) keyWords = words
    }

    fun useDeck(name: String) = outbox.send(ToPc.Profile(name))

    // "key:<id>" is a slider key (plan 6.50): the PC sets only that key's own sound
    fun volume(which: String, volume: Int) = outbox.send(ToPc.Level(which, volume = volume))

    fun mute(which: String, mute: Boolean) = outbox.send(ToPc.Level(which, mute = mute))

    /** One step down (−1) or up (1) of an up and down bar. */
    fun step(which: String, by: Int) = outbox.send(ToPc.Level(which, step = by))

    /** The bar's Mic: OBS mutes or unmutes it; the bar shows what OBS confirms. */
    fun mic() = outbox.send(ToPc.Mic)

    fun fix(what: String) = outbox.send(ToPc.Fix(what))

    fun fixSafe() = fix("safe")

    fun undo() = outbox.send(ToPc.Undo)

    fun meantIt() = outbox.send(ToPc.MicGuard("meant_it"))
    fun guardUnmute() = outbox.send(ToPc.MicGuard("unmute"))
    fun quietOnPurpose() = outbox.send(ToPc.MicGuard("quiet"))
    fun guardPause() = outbox.send(ToPc.MicGuard("pause"))
    fun micSettings() = outbox.send(ToPc.MicGuard("mic_settings"))
    fun guardResume() = outbox.send(ToPc.MicGuard("resume"))

    /** Mic Guard warns: a buzz the first time, and its words in the red banner. */
    fun heardAlert(message: JsonObject) {
        val kind = (message["kind"] as? JsonPrimitive)?.contentOrNull ?: return
        val words = (message["text"] as? JsonPrimitive)?.contentOrNull.orEmpty()
        if (kind !in alerts) buzz()
        alerts = alerts + (kind to words)
        if (kind == "mic_guard") guardApp = (message["app"] as? JsonPrimitive)?.contentOrNull?.take(40)
    }

    fun heardAlertClear(message: JsonObject) {
        val kind = (message["kind"] as? JsonPrimitive)?.contentOrNull ?: return
        alerts = alerts - kind
        if (kind == "mic_guard") {
            guardApp = null
            voiceDb = null
        }
    }

    /** "Your voice right now" while Mic Guard warns: a level only. */
    fun heardVoice(message: JsonObject) {
        voiceDb = (message["db"] as? JsonPrimitive)?.contentOrNull?.toFloatOrNull()
    }

    /** The keys say Waiting for PC now: no tap waits on the old link. */
    fun linkGone() {
        presses.clear()
        keyWords = emptyMap()
    }

    /** Unpaired: nothing of the old PC stays. */
    fun forget() {
        alerts = emptyMap()
        voiceDb = null
        deck = null
        state = null
    }
}
