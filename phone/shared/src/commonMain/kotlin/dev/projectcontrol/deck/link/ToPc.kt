// Each message the phone sends its PC, as its own type (plan 5.23): a misspelt type no
// longer builds. tests/vectors/messages.json holds one of each, which the phone's tests
// check these against and the PC's tests check its handlers against.
package dev.projectcontrol.deck.link

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

sealed class ToPc(val type: String) {
    /** The message's own fields, without its type and id. */
    open fun fields(): Map<String, JsonElement> = emptyMap()

    /** The message as the link sends it, before its id. */
    fun json(): JsonObject = JsonObject(mapOf("type" to JsonPrimitive(type)) + fields())

    /** A tap on a key; a long press or two taps say which (`slot`), push to talk says down or up. */
    class Press(val deck: String, val key: String, val slot: String? = null, val ptt: String? = null) : ToPc("press") {
        override fun fields(): Map<String, JsonElement> = buildMap {
            put("deck", JsonPrimitive(deck))
            put("key", JsonPrimitive(key))
            if (ptt != null) put("ptt", JsonPrimitive(ptt)) else if (slot != null) put("slot", JsonPrimitive(slot))
        }
    }

    class Sound(val sound: String) : ToPc("sound") {
        override fun fields(): Map<String, JsonElement> = mapOf("sound" to JsonPrimitive(sound))
    }

    data object SoundStop : ToPc("sound_stop")

    class SoundTest(val on: Boolean) : ToPc("sound_test") {
        override fun fields(): Map<String, JsonElement> = mapOf("on" to JsonPrimitive(on))
    }

    class RenameMe(val name: String) : ToPc("rename_me") {
        override fun fields(): Map<String, JsonElement> = mapOf("name" to JsonPrimitive(name))
    }

    data object ForgetMe : ToPc("forget_me")

    /** A tile or the notification: `clip`, `mute_everywhere` or `end_stream`. */
    class Quick(val what: String) : ToPc("quick") {
        override fun fields(): Map<String, JsonElement> = mapOf("what" to JsonPrimitive(what))
    }

    /** Put another deck on the phones. */
    class Profile(val name: String) : ToPc("profile") {
        override fun fields(): Map<String, JsonElement> = mapOf("name" to JsonPrimitive(name))
    }

    /** "mic" or "desktop", or "key:<id>" for a slider key's own sound: a volume or a mute. */
    /** `step` is −1 or 1: one step of an up and down bar, which has no level to send. */
    class Level(val which: String, val volume: Int? = null, val mute: Boolean? = null, val step: Int? = null) : ToPc("level") {
        override fun fields(): Map<String, JsonElement> = buildMap {
            if (which.startsWith("key:")) put("key", JsonPrimitive(which.removePrefix("key:"))) else put("which", JsonPrimitive(which))
            if (volume != null) put("volume", JsonPrimitive(volume))
            if (mute != null) put("mute", JsonPrimitive(mute))
            if (step != null) put("step", JsonPrimitive(step))
        }
    }

    data object Mic : ToPc("mic")

    /** Streaming › Giveaway on the PC (plan 7.8): only `draw`, from a held press in Chat. */
    class Giveaway(val what: String) : ToPc("giveaway") {
        override fun fields(): Map<String, JsonElement> = mapOf("what" to JsonPrimitive(what))
    }

    class Fix(val what: String) : ToPc("fix") {
        override fun fields(): Map<String, JsonElement> = mapOf("what" to JsonPrimitive(what))
    }

    /** The check's mic test: the PC listens to OBS's mic level for 5 seconds. */
    data object MicTest : ToPc("mic_test")

    class GoLive(val vertical: Boolean) : ToPc("go_live") {
        override fun fields(): Map<String, JsonElement> = mapOf("vertical" to JsonPrimitive(vertical))
    }

    /** Mic Guard's answers: meant_it, unmute, quiet, pause, mic_settings, resume. */
    class MicGuard(val answer: String) : ToPc("mic_guard") {
        override fun fields(): Map<String, JsonElement> = mapOf("answer" to JsonPrimitive(answer))
    }

    /** Panic: all of it, or one part the PC names. */
    class Panic(val only: String? = null) : ToPc("panic") {
        override fun fields(): Map<String, JsonElement> = if (only == null) emptyMap() else mapOf("only" to JsonPrimitive(only))
    }

    class BringBack(val item: Int) : ToPc("bring_back") {
        override fun fields(): Map<String, JsonElement> = mapOf("item" to JsonPrimitive(item))
    }

    class PanicAgain(val items: List<Int>) : ToPc("panic_again") {
        override fun fields(): Map<String, JsonElement> = mapOf("items" to JsonArray(items.map { JsonPrimitive(it) }))
    }

    data object Undo : ToPc("undo")

    /** Mark the moment, for After the stream. */
    data object Mark : ToPc("mark")

    /** "program" or "preview": OBS's picture of it. */
    class Picture(val which: String) : ToPc("picture") {
        override fun fields(): Map<String, JsonElement> = mapOf("which" to JsonPrimitive(which))
    }

    data object Numbers : ToPc("numbers")

    /** A timer key's list (final design): start its countdown for one of the listed lengths. */
    class Timer(val key: String, val minutes: Int) : ToPc("timer") {
        override fun fields(): Map<String, JsonElement> = mapOf("key" to JsonPrimitive(key), "minutes" to JsonPrimitive(minutes))
    }

    /** The mode banner's Stay on (final design): the mode before, by id, or "" for none. */
    class Mode(val pick: String) : ToPc("mode") {
        override fun fields(): Map<String, JsonElement> = mapOf("pick" to JsonPrimitive(pick))
    }

    /** The tablet's Mic and camera (final design, "Tablet: Meetings"): the call app's own shortcuts for both. */
    data object CallBoth : ToPc("call_both")

    /** The talk timer's slide buttons (final design): "start", "next", "previous" or "black". */
    class Present(val which: String) : ToPc("present") {
        override fun fields(): Map<String, JsonElement> = mapOf("which" to JsonPrimitive(which))
    }

    class DeskSign(val sign: String) : ToPc("desk_sign") {
        override fun fields(): Map<String, JsonElement> = mapOf("sign" to JsonPrimitive(sign))
    }

    /** The show plan's parts, as `encodePlan` writes them. */
    class Plan(val parts: JsonElement) : ToPc("plan") {
        override fun fields(): Map<String, JsonElement> = mapOf("parts" to parts)
    }

    data object PlanStart : ToPc("plan_start")

    data object PlanNext : ToPc("plan_next")

    data object PlanStop : ToPc("plan_stop")

    class Transition(val name: String) : ToPc("transition") {
        override fun fields(): Map<String, JsonElement> = mapOf("name" to JsonPrimitive(name))
    }

    /** I'm back from a break key's break: the PC puts the scene before it on air. */
    data object Break : ToPc("break")

    class Scene(val scene: String) : ToPc("scene") {
        override fun fields(): Map<String, JsonElement> = mapOf("scene" to JsonPrimitive(scene))
    }

    class PreviewFirst(val on: Boolean) : ToPc("preview_first") {
        override fun fields(): Map<String, JsonElement> = mapOf("on" to JsonPrimitive(on))
    }

    class PreviewScene(val scene: String) : ToPc("preview_scene") {
        override fun fields(): Map<String, JsonElement> = mapOf("scene" to JsonPrimitive(scene))
    }

    data object OnAir : ToPc("on_air")

    /** How this phone is (battery, network, versions), with its Effects. */
    class Health(val about: Map<String, JsonElement>, val effects: String, val light: Boolean) : ToPc("health") {
        override fun fields(): Map<String, JsonElement> =
            about - "type" - "id" + mapOf("effects" to JsonPrimitive(effects), "light" to JsonPrimitive(light))
    }

    /** The answer to the PC's ping, with its time back. */
    /** New chat lines for the PC's chat on screen, and any chat that stopped working; no
     *  lines at all says only that this phone still reads chat. Each line is
     *  name, text, color, platform and paid, as the phone shows it. */
    class Chat(val lines: List<Map<String, JsonElement>>, val trouble: Map<String, String>) : ToPc("chat") {
        override fun fields(): Map<String, JsonElement> = mapOf(
            "lines" to JsonArray(lines.map { JsonObject(it) }),
            "trouble" to JsonObject(trouble.mapValues { JsonPrimitive(it.value) }),
        )
    }

    class Pong(val t: JsonElement) : ToPc("pong") {
        override fun fields(): Map<String, JsonElement> = mapOf("t" to t)
    }
}
