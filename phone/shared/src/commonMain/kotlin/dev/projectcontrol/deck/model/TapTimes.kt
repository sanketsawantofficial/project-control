package dev.projectcontrol.deck.model

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/**
 * The test report's tap times (plan 8.14): each tap from the touch to the PC's answer,
 * which the PC sends only once OBS has answered. A time rides along on the next message
 * to the PC as `tapMs`, one per message, so timing never adds a message of its own. The PC
 * keeps them only while its Settings › Test report is on, and nothing leaves the PC.
 */
class TapTimes(private val keep: Int = 20) {
    private val waiting = ArrayDeque<Long>()

    /** A tap's answer came: [ms] from touch to answer. */
    fun answered(ms: Long) {
        if (ms < 0) return
        waiting.addLast(ms)
        while (waiting.size > keep) waiting.removeFirst()
    }

    /** [message] with the oldest waiting time added, or as it was when none waits. */
    fun onto(message: JsonObject): JsonObject {
        val ms = waiting.firstOrNull() ?: return message
        return JsonObject(message + ("tapMs" to JsonPrimitive(ms)))
    }

    /** The message went: its time is no longer waiting. */
    fun sent(message: JsonObject) {
        if (message.containsKey("tapMs")) waiting.removeFirstOrNull()
    }

    val count: Int get() = waiting.size
}
