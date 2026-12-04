// Keys with live numbers (module 60): time live, dropped frames, sending speed, OBS's
// processor use, clips saved this stream. Each shows
// dashes until OBS's own stream status sends it: never a guess, never a stale number.
package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.longOrNull

const val NO_NUMBER = "– –"

fun isNumberKey(kind: String): Boolean = kind.startsWith("number.")

/** Whether a page shows any number key, so the phone asks for numbers only then. */
fun wantsNumbers(keys: List<Key>): Boolean = keys.any { isNumberKey(it.kind) }

/** The number a key shows, from the PC's `numbers`; dashes until it has one. */
fun numberWords(kind: String, numbers: JsonObject?): String {
    fun number(name: String) = (numbers?.get(name) as? JsonPrimitive)?.longOrNull
    return when (kind) {
        "number.live" -> number("liveFor")?.let { s -> "${s / 3600}:${(s / 60 % 60).pad()}:${(s % 60).pad()}" }
        "number.dropped" -> {
            val dropped = number("dropped")
            val frames = number("frames")
            if (dropped == null || frames == null) {
                null
            } else if (frames == 0L) {
                "$dropped"
            } else {
                val tenths = dropped * 1000 / frames
                "$dropped (${tenths / 10}.${tenths % 10}%)"
            }
        }
        "number.speed" -> number("kbps")?.let { "$it kbps" }
        "number.cpu" -> number("cpu")?.let { "$it%" }
        "number.clips" -> number("clips")?.let { if (it == 1L) "1 clip" else "$it clips" }
        else -> null
    } ?: NO_NUMBER
}

private fun Long.pad() = toString().padStart(2, '0')
