package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key

/** How the PC answered a tap. */
enum class Answer { Waiting, Done, Failed }

/**
 * A tap waiting for OBS (build guide: key states). The key keeps what OBS confirmed for the
 * first 150 ms; then it says what it's doing ("Switching…"); with no answer after 2 s it
 * says "Didn't work"; after 3 s it shows what OBS confirms again. A state change from OBS
 * ends it at once. The tap alone never lights a key.
 */
data class KeyPress(
    val key: Key,
    /** When it was tapped, in ms on the phone's own clock. */
    val at: Long,
    /** What the key said when it was tapped. */
    val before: String,
    val answer: Answer = Answer.Waiting,
    val answeredAt: Long = 0,
)

const val PENDING_AFTER = 150L
const val DIDNT_WORK_AFTER = 2000L
const val BACK_AFTER = 3000L
/** How long a refused tap says Didn't work. */
const val FAILED_FOR = 1500L

/** What a key says while its tap waits for OBS. */
fun pendingWord(key: Key, before: String): String = when (key.kind) {
    "scene" -> "Switching…"
    "mute" -> "Muting…"
    "unmute" -> "Unmuting…"
    "mute.toggle" -> if (before == "Muted") "Unmuting…" else "Muting…"
    "hide" -> "Hiding…"
    "show" -> "Showing…"
    else -> "Working…"
}

/** What the key says now instead of OBS's state, or null to show OBS's state. */
fun pressWords(press: KeyPress, now: Long, current: String): String? {
    if (current != press.before) return null // OBS said something changed: that wins
    return when (press.answer) {
        Answer.Done -> null
        Answer.Failed -> if (now < press.answeredAt + FAILED_FOR) "Didn't work" else null
        Answer.Waiting -> {
            val waited = now - press.at
            when {
                waited < PENDING_AFTER -> null
                waited < DIDNT_WORK_AFTER -> pendingWord(press.key, press.before)
                waited < BACK_AFTER -> "Didn't work"
                else -> null
            }
        }
    }
}

/** A tap is over once it can't say anything more. */
fun pressOver(press: KeyPress, now: Long, current: String): Boolean =
    current != press.before ||
        press.answer == Answer.Done ||
        (press.answer == Answer.Failed && now >= press.answeredAt + FAILED_FOR) ||
        (press.answer == Answer.Waiting && now >= press.at + BACK_AFTER)
