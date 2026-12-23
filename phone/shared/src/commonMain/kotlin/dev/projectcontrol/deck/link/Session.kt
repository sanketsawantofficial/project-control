// The phone's side of one connection to the PC, as messages only: what to send when
// the PC says hello, and what each answer means. The encrypted socket around it comes
// next; this part is tested without a network. Messages as in docs/rebuild-architecture.md.
package dev.projectcontrol.deck.link

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

/** This phone as the PC knows it, once paired. The secret never leaves the phone. */
data class Pairing(val phoneId: String, val secret: String, val pcName: String, val fingerprint: String)

/** Why the PC won't talk, in the PC's words, and what the phone should do about it. */
data class Refusal(val kind: String, val text: String) {
    /** Pairing again is the only way back: the PC forgot this phone, or the proof failed. */
    val pairAgain: Boolean get() = kind == "unknown_phone" || kind == "bad_proof"
    /** Pairing itself didn't work (a used or old code, No on the PC, no answer): nothing to
     *  reach again, only a new code. */
    val startOver: Boolean get() = kind in setOf("ticket", "declined", "timeout", "busy", "malformed")
    /** Trying the same thing again may work by itself. */
    val canRetry: Boolean get() = !pairAgain && !update && !startOver
    /** The PC needs a newer phone app. */
    val update: Boolean get() = kind == "version"
    /** Only a warning: the link stays open. */
    val keepsLink: Boolean get() = kind == "too_fast"
}

/** What happened, for the screen. */
sealed interface Event {
    data class Send(val message: JsonObject) : Event
    data class Paired(val pairing: Pairing) : Event
    data class SignedIn(val pcName: String) : Event
    data class Code(val digits: String) : Event
    data class Refused(val refusal: Refusal) : Event
    data class FromPc(val message: JsonObject) : Event
}

/** How this connection starts: signing in as a paired phone, or pairing. */
sealed interface Start {
    data class SignIn(val pairing: Pairing) : Start
    data class WithTicket(val ticket: String, val phoneName: String) : Start
    /** Without the camera: `nonce` is 16 random bytes the phone keeps until it reveals them. */
    class WithNumbers(val phoneName: String, val nonce: ByteArray) : Start
}

/**
 * One connection's conversation. Feed it each message from the PC; it answers with what
 * to send and what happened. `fingerprint` is the certificate this connection checked.
 */
class Session(private val start: Start, private val fingerprint: String) {
    var signedIn: Boolean = false
        private set

    /** The PC's name, from its hello. ("paired" and "welcome" carry the phone's name.) */
    private var pcName: String = ""

    fun hear(message: JsonObject): List<Event> {
        val type = message.text("type")
        if (type == "refused") {
            return listOf(Event.Refused(Refusal(message.text("kind").orEmpty(), message.text("text").orEmpty())))
        }
        // After "paired" the PC also says "welcome": the phone is already in
        if (signedIn) return if (type == "welcome") emptyList() else listOf(Event.FromPc(message))
        return when (type) {
            "hello" -> {
                if (message["v"]?.jsonPrimitive?.intOrNull != LINK_VERSION) {
                    listOf(Event.Refused(Refusal("version", "The PC app is a different version. Update both apps.")))
                } else {
                    pcName = message.text("pc").orEmpty()
                    listOf(Event.Send(first(message.text("challenge").orEmpty())))
                }
            }
            "pair_nonce" -> {
                val numbers = start as? Start.WithNumbers ?: return emptyList()
                val pcNonce = message.text("nonce")?.let { runCatching { decode64(it) }.getOrNull() }
                    ?: return listOf(Event.Refused(Refusal("malformed", "The PC sent a broken number")))
                val code = pairCode(decode64(fingerprint), numbers.nonce, pcNonce)
                listOf(
                    Event.Code(code),
                    Event.Send(message("pair_reveal") { put("nonce", encode64(numbers.nonce)) }),
                )
            }
            "pair_wait" -> emptyList()
            "paired" -> {
                val id = message.text("phone")
                val secret = message.text("secret")
                if (id == null || secret == null || start is Start.SignIn) return emptyList()
                signedIn = true
                val pairing = Pairing(id, secret, pcName, fingerprint)
                listOf(Event.Paired(pairing), Event.SignedIn(pairing.pcName))
            }
            "welcome" -> {
                if (start !is Start.SignIn) return emptyList()
                signedIn = true
                listOf(Event.SignedIn(pcName.ifEmpty { start.pairing.pcName }))
            }
            else -> emptyList()
        }
    }

    private fun first(challenge: String): JsonObject = when (start) {
        is Start.SignIn -> message("auth") {
            put("phone", start.pairing.phoneId)
            put("proof", signInProof(start.pairing.secret, challenge, fingerprint))
        }
        is Start.WithTicket -> message("pair") {
            put("ticket", start.ticket)
            put("name", start.phoneName)
        }
        is Start.WithNumbers -> message("pair_start") {
            put("name", start.phoneName)
            put("commit", pairCommit(start.nonce))
        }
    }

    private fun message(type: String, fill: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit) =
        buildJsonObject {
            put("type", type)
            put("v", LINK_VERSION)
            fill()
        }
}

private fun JsonObject.text(name: String): String? = (this[name] as? JsonPrimitive)?.contentOrNull
