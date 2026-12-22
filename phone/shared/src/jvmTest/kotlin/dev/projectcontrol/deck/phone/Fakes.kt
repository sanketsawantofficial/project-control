package dev.projectcontrol.deck.phone

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** A clock the test moves by hand: tasks run when their time comes, in order. */
class FakePace(var time: Long = 1_000_000) : Pace {
    private class Waiting(val at: Long, val order: Int, val task: Task)
    private val waiting = mutableListOf<Waiting>()
    private var order = 0

    override fun now(): Long = time
    override fun later(ms: Long, task: Task) {
        waiting += Waiting(time + ms, order++, task)
    }
    override fun cancel(task: Task) {
        waiting.removeAll { it.task === task }
    }
    override fun cancelAll() = waiting.clear()

    /** Move the clock on by [ms], running each task whose time comes. */
    fun advance(ms: Long) {
        val until = time + ms
        while (true) {
            val next = waiting.filter { it.at <= until }.minWithOrNull(compareBy<Waiting>({ it.at }, { it.order })) ?: break
            waiting.remove(next)
            time = next.at
            next.task.run()
        }
        time = until
    }
}

/** What the phone keeps, in memory. */
class MemoryKeep : PhoneKeep {
    override var tallyScene: String? = null
    override var jobScreen: String? = null
    override var deskSign: String? = null
    override var language: String = ""
    override var countdown: Int = 0
    override var keySize: String = ""
    override var textSize: Int = 100
    override var panicLeft: Boolean = false
    override var pageLayouts: String? = null
    override var signFollows: Boolean = false
    override var welcomed: Boolean = false
    override var tourDone: Boolean = false
    override var planSent: Boolean = false
    override var plan: String? = null
    override var reminder: Int = 0
    override var clockReminders: String? = null
    override var effects: String = ""
    override var options: String? = null
    override var phoneLabel: String? = null
}

/** A link to a PC that takes every message, or none while [up] is false. */
class FakeLink {
    val sent = mutableListOf<JsonObject>()
    var up = true
    val send: (JsonObject) -> Boolean = { message -> if (up) { sent += message; true } else false }

    fun types(): List<String> = sent.map { (it["type"] as JsonPrimitive).content }
    fun last(): JsonObject = sent.last()
    fun lastId(): String = (sent.last()["id"] as JsonPrimitive).content

    /** The PC's answer to the last message. */
    fun ack(vararg fields: Pair<String, Any>): JsonObject = JsonObject(
        mapOf("type" to JsonPrimitive("ack"), "id" to JsonPrimitive(lastId())) + fields.associate { (name, value) ->
            name to when (value) {
                is Boolean -> JsonPrimitive(value)
                is Number -> JsonPrimitive(value)
                is JsonObject -> value
                is kotlinx.serialization.json.JsonArray -> value
                else -> JsonPrimitive(value.toString())
            }
        },
    )
}

fun outboxOn(link: FakeLink, unreached: () -> Unit = {}): Outbox = Outbox(unreached).also { it.link = link.send }

fun JsonObject.text(name: String): String? = (this[name] as? JsonPrimitive)?.contentOrNull
