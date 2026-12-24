// The Wear OS watch deck (owner's pick, 16 Dec): Panic, the mic and a few keys on the
// wrist. The watch never talks to the PC: it asks the phone, over the watch's own link to
// the phone (Google's Wear OS data layer), and the phone runs it as its own tap. What the
// watch shows is only what the phone shows: OBS-confirmed state, never a guess.
//
// The messages, by path:
//   watch → phone  /krez/hello   (nothing)      send the deck now
//   watch → phone  /krez/press   key id         tap that key (only one of the watch's keys)
//   watch → phone  /krez/panic   (nothing)      Panic, after a press and hold on the watch
//   watch → phone  /krez/mic     (nothing)      the bar's Mic: mute or unmute
//   watch → phone  /krez/level   "id|1" or "id|-1"  one crown click up or down on a bar key
//   phone → watch  /krez/deck    JSON           what to show (see [watchDeck])
package dev.projectcontrol.deck.watch

import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Tone
import dev.projectcontrol.deck.model.keyState
import dev.projectcontrol.deck.model.showsOn
import dev.projectcontrol.deck.ui.Language
import dev.projectcontrol.deck.ui.SLIDER_KINDS
import dev.projectcontrol.deck.ui.STEPS_KIND
import dev.projectcontrol.deck.ui.sliderLevel
import dev.projectcontrol.deck.ui.isNumberKey
import dev.projectcontrol.deck.ui.liveAny
import dev.projectcontrol.deck.ui.micMuted
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

const val WATCH_HELLO = "/krez/hello"
const val WATCH_PRESS = "/krez/press"
const val WATCH_PANIC = "/krez/panic"
const val WATCH_MIC = "/krez/mic"
const val WATCH_DECK = "/krez/deck"
const val WATCH_LEVEL = "/krez/level"

/** The watch says hello again this often while its screen is on, so the phone keeps the link
 *  to the PC open with its own app closed; it lets go soon after the last one. */
const val WATCH_HELLO_EVERY_MS = 20_000L

/** Nothing heard from the phone by then: the watch says to open the app there. */
const val WATCH_WAITS_MS = 10_000L

/** Keys on the watch: a few, big enough for a finger on a small round screen. */
const val WATCH_KEYS = 6

/**
 * How far the crown or bezel turns for one step of a bar key, in the scroll pixels the
 * watch reports: about one click of a crown. To be tuned on real watches.
 */
const val WATCH_CROWN_STEP_PX = 40f

/** How long Panic is held on the watch before it runs: long enough not to happen by a brush of the sleeve. */
const val WATCH_PANIC_HOLD_MS = 800L

/** One key as the watch shows it: its name, icon, and the phone's words and tone for it. */
data class WatchKey(
    val id: String,
    val label: String,
    val icon: String,
    val words: String,
    val tone: Tone,
    /** A bar key (final design, "The same bar key on every device"): the crown steps it. */
    val bar: Boolean = false,
    /** Its level as the PC read it, 0 to 100; null when there's none to show (an up and down bar). */
    val level: Int? = null,
)

/** What the watch shows. */
data class WatchDeck(
    /** The phone is connected to its PC. */
    val connected: Boolean,
    val live: Boolean,
    /** OBS's mic: muted, on, or null when there's no mic to show. */
    val micMuted: Boolean?,
    val hasPanic: Boolean,
    val keys: List<WatchKey>,
    /** The PC's last answer ("Hidden. Tap Undo to bring it back."), if any. */
    val note: String?,
    /** The first warning now (Mic Guard's or the stream's), in the PC's words. */
    val warning: String?,
    /** The phone's language (Look › Language): the watch shows the app's words in it. */
    val language: Language = Language.English,
    /** The phone has a PC to reach, and is reaching for it now. */
    val paired: Boolean = false,
    val trying: Boolean = false,
) {
    companion object {
        /** Before the phone has said anything. */
        val Waiting = WatchDeck(false, false, null, false, emptyList(), null, null, trying = true)
    }
}

/**
 * The keys a watch may show and press. The keys picked for it on the PC (the key menu's On
 * the watch), from any page or folder, in order; with none picked, the first page's own
 * keys. Bar keys are stepped with the crown. Never folders, keys that only show a number, keys held to end a stream
 * (those stay on the phone, where they're held on purpose), keys whose module is off, or
 * keys kept off the watch (Show on).
 */
fun watchKeys(deck: Deck): List<Key> {
    fun fits(key: Key) =
        key.kind != "group" && key.kind != "none" && key.pages.isEmpty() && !key.hold &&
            !isNumberKey(key.kind) && key.moduleOff.isEmpty() &&
            key.showsOn("watch")
    val picked = deck.pages
        .flatMap { page -> page.keys.flatMap { key -> listOf(key) + key.pages.flatMap { it.keys } } }
        .filter { it.onWatch && fits(it) }
    val keys = picked.ifEmpty { deck.pages.firstOrNull()?.keys.orEmpty().filter(::fits) }
    // The watch's own order from the PC, if it has one: those keys first, as it has them
    val ordered = if (deck.watchOrder.isEmpty()) keys else keys.sortedBy { key ->
        deck.watchOrder.indexOf(key.id).let { if (it < 0) Int.MAX_VALUE else it }
    }
    return ordered.take(WATCH_KEYS)
}

/** The key the watch asked for, if it is one the watch may press now. */
fun watchKey(deck: Deck?, id: String): Key? = deck?.let { watchKeys(it) }?.firstOrNull { it.id == id }

/** What the phone sends the watch, as JSON. */
fun watchDeck(
    connected: Boolean,
    deck: Deck?,
    state: JsonObject?,
    alerts: Map<String, String>,
    note: String?,
    language: Language = Language.English,
    paired: Boolean = false,
    trying: Boolean = false,
): JsonObject =
    buildJsonObject {
        put("paired", paired)
        put("trying", trying)
        put("language", language.name)
        put("connected", connected && deck != null)
        put("live", liveAny(state))
        micMuted(state)?.let { put("mic", if (it) "muted" else "on") }
        put("panic", deck?.hasPanic == true)
        put(
            "keys",
            buildJsonArray {
                if (connected && deck != null) {
                    for (key in watchKeys(deck)) {
                        val (words, tone) = keyState(key, state)
                        add(
                            buildJsonObject {
                                put("id", key.id)
                                put("label", key.label)
                                put("icon", key.icon)
                                put("words", words)
                                put("tone", tone.name)
                                if (key.kind in SLIDER_KINDS) {
                                    put("bar", true)
                                    if (key.kind != STEPS_KIND) sliderLevel(key, state)?.let { put("level", it.volume) }
                                }
                            },
                        )
                    }
                }
            },
        )
        note?.takeIf { it.isNotBlank() }?.let { put("note", it) }
        alerts.values.firstOrNull()?.let { put("warning", it) }
    }

/** Read what the phone sent; anything that isn't that reads as Waiting. */
fun readWatchDeck(bytes: ByteArray): WatchDeck {
    val json = runCatching { Json.parseToJsonElement(bytes.decodeToString()).jsonObject }.getOrNull()
        ?: return WatchDeck.Waiting
    fun text(o: JsonObject, name: String) = (o[name] as? JsonPrimitive)?.contentOrNull
    fun flag(name: String) = (json[name] as? JsonPrimitive)?.booleanOrNull == true
    val keys = (json["keys"] as? JsonArray).orEmpty().mapNotNull { item ->
        val o = item as? JsonObject ?: return@mapNotNull null
        val id = text(o, "id") ?: return@mapNotNull null
        WatchKey(
            id = id,
            label = text(o, "label").orEmpty().take(40),
            icon = text(o, "icon").orEmpty(),
            words = text(o, "words").orEmpty().take(40),
            tone = Tone.entries.firstOrNull { it.name == text(o, "tone") } ?: Tone.Neutral,
            bar = (o["bar"] as? JsonPrimitive)?.booleanOrNull == true,
            level = (o["level"] as? JsonPrimitive)?.contentOrNull?.toIntOrNull()?.coerceIn(0, 100),
        )
    }.take(WATCH_KEYS)
    return WatchDeck(
        connected = flag("connected"),
        live = flag("live"),
        micMuted = when (text(json, "mic")) {
            "muted" -> true
            "on" -> false
            else -> null
        },
        hasPanic = flag("panic"),
        keys = keys,
        note = text(json, "note")?.take(80),
        warning = text(json, "warning")?.take(160),
        language = Language.entries.firstOrNull { it.name == text(json, "language") } ?: Language.English,
        paired = flag("paired"),
        trying = flag("trying"),
    )
}

/** The watch's one line at the top, in plain words. */
fun watchStatus(deck: WatchDeck): String = when {
    !deck.connected && deck.trying -> "Reaching your PC…"
    !deck.connected && deck.paired -> "Can't reach your PC. Is it on?"
    !deck.connected -> "Open the app on your phone"
    deck.live -> "On air"
    else -> "Connected"
}

/** What one crown click on a bar key asks the PC for: a new level, or one step of an up and down bar. */
data class WatchLevel(val which: String, val volume: Int? = null, val step: Int? = null)

/**
 * A crown click from the watch ("id|1" up, "id|-1" down) as the phone sends it to the PC:
 * the key's level moved by its step (Edit deck's Steps, 5 to start with), kept between 0
 * and 100, or one step of an up and down bar. Null for a key the watch doesn't show, one
 * that isn't a bar, or a level the PC hasn't read.
 */
fun watchLevel(deck: Deck?, state: JsonObject?, message: String): WatchLevel? {
    val id = message.substringBeforeLast('|')
    val by = message.substringAfterLast('|').toIntOrNull()?.coerceIn(-1, 1)?.takeIf { it != 0 } ?: return null
    val key = watchKey(deck, id)?.takeIf { it.kind in SLIDER_KINDS } ?: return null
    if (key.kind == STEPS_KIND) return WatchLevel("key:${key.id}", step = by)
    val level = sliderLevel(key, state) ?: return null
    return WatchLevel(level.which, volume = (level.volume + by * key.bar.step).coerceIn(0, 100))
}
