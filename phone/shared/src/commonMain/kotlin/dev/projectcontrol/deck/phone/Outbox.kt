// The connection's side of the phone app (plan 5.23): each message to the PC gets an id,
// and the PC's `ack` for it comes back to whoever sent it.
package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.model.TapTimes
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

class Outbox(
    /** The PC can't be reached: nothing was sent (the deck's top line says so). */
    private val unreached: () -> Unit = {},
) {
    /** The link's send while there is one: false when the PC can't be reached. */
    var link: ((JsonObject) -> Boolean)? = null

    /** Each tap's time to the PC's answer, for its test report (plan 8.14). */
    val tapTimes = TapTimes()

    private var nextId = 1
    /** What to do with the answer to a message, by its id. */
    private val answers = mutableMapOf<String, (JsonObject) -> Unit>()
    /** Messages whose answers always show: Panic and Undo. */
    private val safetyIds = mutableSetOf<String>()
    /** Key taps waiting for their answer: a tap that worked answers on the key, never in a note. */
    private val tapIds = mutableSetOf<String>()
    /** Answers that never show: pictures and numbers, asked for every 2 s. */
    private val quietIds = mutableSetOf<String>()

    /** Send [message]; its answer goes to [answer]. `false` when the PC can't be reached:
     *  then nothing was sent. A [quiet] message's answer never shows a note. */
    fun send(message: ToPc, quiet: Boolean = false, answer: ((JsonObject) -> Unit)? = null): Boolean {
        val id = (nextId++).toString()
        val withId = tapTimes.onto(JsonObject(message.json() + ("id" to JsonPrimitive(id))))
        if (link?.invoke(withId) != true) {
            unreached()
            return false
        }
        tapTimes.sent(withId)
        if (message is ToPc.Panic || message == ToPc.Undo) safetyIds += id
        if (message is ToPc.Press) tapIds += id
        if (quiet) quietIds += id
        if (answer != null) answers[id] = answer
        return true
    }

    /** Send without a word when it can't go: the desk sign, the answer to a ping, the
     *  phone's health. [timed] carries the taps' times, as health does. */
    fun sendQuietly(message: ToPc, timed: Boolean = false): Boolean {
        val plain = JsonObject(message.json() + ("id" to JsonPrimitive((nextId++).toString())))
        val withTimes = if (timed) tapTimes.onto(plain) else plain
        if (link?.invoke(withTimes) != true) return false
        if (timed) tapTimes.sent(withTimes)
        return true
    }

    /** What an `ack` says once its sender has it, or null when it never shows. */
    class Ack(
        /** Panic's or Undo's: always shows. */
        val safety: Boolean,
        /** A key tap's: a tap that worked shows on the key, not in a note. */
        val tap: Boolean,
        val worked: Boolean,
        /** The PC's words for it, if any. */
        val said: String?,
    )

    fun ack(message: JsonObject): Ack? {
        val id = (message["id"] as? JsonPrimitive)?.contentOrNull
        id?.let { answers.remove(it) }?.invoke(message)
        if (id != null && quietIds.remove(id)) return null
        return Ack(
            safety = id != null && safetyIds.remove(id),
            tap = id != null && tapIds.remove(id),
            worked = (message["ok"] as? JsonPrimitive)?.booleanOrNull == true,
            said = (message["toast"] as? JsonPrimitive)?.contentOrNull ?: (message["text"] as? JsonPrimitive)?.contentOrNull,
        )
    }

    /** A new link never answers the old one's messages. */
    fun linkGone() {
        answers.clear()
        quietIds.clear()
    }
}
