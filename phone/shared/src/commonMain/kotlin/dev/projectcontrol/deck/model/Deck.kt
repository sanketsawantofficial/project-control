// The deck as the PC sends it ("deck" message, pc/core/src/hub.rs), and what each key
// says, from OBS's confirmed state only ("state" message). The same rules as the PC's
// own Deck screen (pc/app/src/words.rs, key_state): the phone never guesses.
package dev.projectcontrol.deck.model

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

data class Deck(
    val id: String,
    val name: String,
    val decks: List<String>,
    val pages: List<Page>,
    val bar: List<Key>,
    val hasPanic: Boolean,
    val usesObs: Boolean,
    /** The Twitch channel whose chat the phone shows, if the person set one. */
    val twitch: String? = null,
    /** The YouTube channel or stream whose chat the phone shows, as the person typed it. */
    val youtube: String? = null,
    /** The Kick channel whose chat the phone shows. */
    val kick: String? = null,
    /** Where Sounds and Chat sit among the pages, as set on the PC: "page" is the next page. */
    val tabOrder: List<String> = emptyList(),
    /** The watch's own order of keys, by id, set in the PC's Edit for › Watch; empty follows the deck's. */
    val watchOrder: List<String> = emptyList(),
    /** The tablet's own order of keys, by id, set in the PC's Edit for › Tablet; empty follows the deck's. */
    val tabletOrder: List<String> = emptyList(),
    /** Sounds or Chat hidden on the PC for this deck's phones. */
    val hideTabs: Set<String> = emptySet(),
    /** The person's name from the PC's Settings › Profile; empty for none. */
    val meName: String = "",
    /** One of the key colours, or empty: the circle behind their initial. */
    val meColor: String = "",
    /** Their own picture as "picture:<id>" (plan 5.3); its pixels come as a key picture. */
    val mePicture: String = "",
    /** Each deck's tab icon by name (plan 6.30), in the order of [decks]; empty for the deck icon. */
    val deckIcons: List<String> = emptyList(),
    /** Modules switched off on the PC (plan 6.35): their tools and jobs hide here too. */
    val modulesOff: Set<String> = emptySet(),
    /**
     * Page switches off on the PC inside modules that are on (plan 6.108): "plan" hides the
     * Plan tool. Empty from an older PC, which keeps today's tools.
     */
    val switchesOff: Set<String> = emptySet(),
)

/** A page; [icon] is its tab's icon by name (plan 6.30), or empty for none. */
/** A page; `bar` is its own pins when the PC's bar changes with the page (plan 6.61). */
data class Page(val id: String, val name: String, val keys: List<Key>, val icon: String = "", val bar: List<Key>? = null)

data class Key(
    val id: String,
    val label: String,
    val icon: String,
    /** The action ("scene", "mute.toggle"…), or "group" for a folder, "steps", "none". */
    val kind: String,
    val needsObs: Boolean,
    /** Ends a stream or recording: pressed and held, never a tap. */
    val hold: Boolean,
    val color: String = "",
    val scene: String? = null,
    /** A vertical stream's scene key: its scene there (plan 6.33). */
    val vscene: String? = null,
    val source: String? = null,
    val steps: Int = 0,
    val pages: List<Page> = emptyList(),
    /** What a long press does instead, by name; null when it does nothing else. */
    val longPress: String? = null,
    /** What two quick taps do, by name. Only these keys wait a moment after a tap. */
    val doubleTap: String? = null,
    /** What a tap does while Shift is on, by name, with its icon. */
    val shift: String? = null,
    val shiftIcon: String = "",
    /** The icon says it all (plan 5.6): the key shows it alone unless Show words is on. */
    val iconOnly: Boolean = false,
    /** The switched-off module this key needs, by name (plan 6.35); empty when none. */
    val moduleOff: String = "",
    /** What the key says while it's off (plan 6.108): "Show plan is off"; empty from an older PC. */
    val offSays: String = "",
    /**
     * A key that takes turns (plan 9.14): each tap's name and icon in order, the first
     * being the key itself. Empty for a key that does the same on every tap.
     */
    val ways: List<Way> = emptyList(),
    /**
     * Where the key doesn't show (the PC key menu's Show on): "phone", "tablet", "watch"
     * (and the PC's own "mini" and "pc"). Its place stays, empty. Empty: everywhere.
     */
    val hideOn: List<String> = emptyList(),
    /** Picked for the watch (the PC key menu's On the watch). */
    val onWatch: Boolean = false,
    /** How a bar key feels, as set in the PC's Edit deck (final design, "Edit deck: a bar key"). */
    val bar: BarFeel = BarFeel(),
)

/**
 * A bar key's options: how far a step goes, how far the finger travels from bottom to top
 * (a share of the key's height), a saved level that ticks harder, sending only on let go,
 * how many keys tall it stands, and a tap that mutes in place of opening − and +.
 */
data class BarFeel(
    val step: Int = 5,
    val travel: Float = 1f,
    val saved: Int? = null,
    val letGo: Boolean = false,
    val tall: Int = 1,
    val tapMutes: Boolean = false,
)

private fun barFeelOf(value: Any?): BarFeel {
    val bar = value as? JsonObject ?: return BarFeel()
    return BarFeel(
        step = (bar["step"] as? JsonPrimitive)?.intOrNull?.takeIf { it in listOf(1, 5, 10) } ?: 5,
        travel = when (bar.text("travel")) {
            "short" -> 0.6f
            "long" -> 1.6f
            else -> 1f
        },
        saved = (bar["saved"] as? JsonPrimitive)?.intOrNull?.takeIf { it in 0..100 },
        letGo = bar.flag("letGo"),
        tall = (bar["tall"] as? JsonPrimitive)?.intOrNull?.coerceIn(1, 3) ?: 1,
        tapMutes = bar.text("tap") == "mute",
    )
}

/** It shows on this screen: "phone", "tablet" or "watch". */
fun Key.showsOn(place: String): Boolean = place !in hideOn

/** One of the jobs a key takes turns between: its name and icon. */
data class Way(val label: String, val icon: String)

/** Which of its ways a key's next tap runs, from 0, as the PC said; 0 when it hasn't. */
fun turnOf(key: Key, state: JsonObject?): Int {
    if (key.ways.size < 2) return 0
    val turn = ((state?.get("turns") as? JsonObject)?.get(key.id) as? JsonPrimitive)?.intOrNull ?: 0
    return if (turn in key.ways.indices) turn else 0
}

/** How a key that takes turns shows: the name and icon of what its next tap runs. */
fun turned(key: Key, state: JsonObject?): Key {
    val turn = turnOf(key, state)
    if (turn == 0) return key
    val way = key.ways[turn]
    return key.copy(label = way.label, icon = way.icon, iconOnly = false)
}

/** The slot names a press sends, as the PC knows them. */
const val LONG_PRESS = "long_press"

/** A key held to talk: the mic is on while it's held (`ptt` down), muted when let go. */
const val PUSH_TO_TALK = "mic.push_to_talk"

/** Hold a shortcut: the PC keeps its keys down while this key is held (`ptt` too). */
const val HOLD_KEYS = "hotkey.hold"

/** A key that works for as long as it's held: down does it, letting go undoes it. */
fun worksWhileHeld(kind: String): Boolean = kind == PUSH_TO_TALK || kind == HOLD_KEYS
const val PTT_DOWN = "ptt_down"
const val PTT_UP = "ptt_up"
const val DOUBLE_TAP = "double_tap"
const val SHIFT = "shift"

/** How a key's words look: never colour alone, the words always say it too. */
enum class Tone { Neutral, Ok, Live, Off }

/** Read a "deck" message. Null if it isn't one. */
fun readDeck(message: JsonObject): Deck? {
    if (message.text("type") != "deck") return null
    return Deck(
        id = message.text("id").orEmpty(),
        name = message.text("profile").orEmpty(),
        decks = (message["profiles"] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull },
        pages = pagesOf(message["pages"]),
        bar = keysOf(message["bar"]),
        hasPanic = message.flag("panic"),
        usesObs = message["usesObs"]?.let { (it as? JsonPrimitive)?.booleanOrNull } ?: true,
        twitch = (message["chat"] as? JsonObject)?.text("twitch")?.let { dev.projectcontrol.deck.chat.twitchChannel(it) },
        youtube = (message["chat"] as? JsonObject)?.text("youtube")?.trim()?.takeIf { dev.projectcontrol.deck.chat.youtubeTarget(it) != null },
        kick = (message["chat"] as? JsonObject)?.text("kick")?.let { dev.projectcontrol.deck.chat.kickChannel(it) },
        tabOrder = words((message["tabs"] as? JsonObject)?.get("order")).take(200),
        watchOrder = words(message["watchOrder"]).take(200),
        tabletOrder = words(message["tabletOrder"]).take(1000),
        hideTabs = words((message["tabs"] as? JsonObject)?.get("hide")).toSet(),
        meName = (message["me"] as? JsonObject)?.text("name").orEmpty().take(40),
        meColor = (message["me"] as? JsonObject)?.text("color").orEmpty(),
        mePicture = (message["me"] as? JsonObject)?.text("picture").orEmpty()
            .takeIf { Regex("picture:[0-9a-f]{16}").matches(it) }.orEmpty(),
        deckIcons = (message["profileIcons"] as? JsonArray).orEmpty().map { (it as? JsonPrimitive)?.contentOrNull.orEmpty().take(40) },
        modulesOff = words(message["modulesOff"]).take(20).toSet(),
        switchesOff = words(message["switchesOff"]).take(20).toSet(),
    )
}

private fun words(value: Any?): List<String> =
    (value as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }

private fun pagesOf(value: Any?): List<Page> = (value as? JsonArray).orEmpty().mapNotNull { item ->
    val page = item as? JsonObject ?: return@mapNotNull null
    Page(
        page.text("id").orEmpty(), page.text("name").orEmpty(), keysOf(page["keys"]), page.text("icon").orEmpty().take(40),
        bar = (page["bar"] as? JsonArray)?.let { keysOf(it) },
    )
}

private fun keysOf(value: Any?): List<Key> = (value as? JsonArray).orEmpty().mapNotNull { item ->
    val key = item as? JsonObject ?: return@mapNotNull null
    Key(
        id = key.text("id") ?: return@mapNotNull null,
        label = key.text("label").orEmpty(),
        icon = key.text("icon").orEmpty(),
        kind = key.text("kind") ?: "none",
        needsObs = key.flag("needsObs"),
        hold = key.flag("hold"),
        color = key.text("color").orEmpty(),
        scene = key.text("scene"),
        vscene = key.text("vscene"),
        source = key.text("source"),
        steps = (key["steps"] as? JsonPrimitive)?.intOrNull ?: 0,
        pages = pagesOf(key["pages"]),
        // A key held to use keeps its long press for that
        longPress = if (key.flag("hold")) null else ((key["slots"] as? JsonObject)?.get(LONG_PRESS) as? JsonObject)?.text("label"),
        doubleTap = ((key["slots"] as? JsonObject)?.get(DOUBLE_TAP) as? JsonObject)?.text("label"),
        shift = ((key["slots"] as? JsonObject)?.get(SHIFT) as? JsonObject)?.text("label"),
        shiftIcon = ((key["slots"] as? JsonObject)?.get(SHIFT) as? JsonObject)?.text("icon").orEmpty(),
        iconOnly = key.flag("iconOnly"),
        moduleOff = key.text("moduleOff").orEmpty().take(40),
        offSays = key.text("offSays").orEmpty().take(40),
        ways = (key["ways"] as? JsonArray).orEmpty().mapNotNull { it as? JsonObject }
            .map { Way(it.text("label").orEmpty().take(40), it.text("icon").orEmpty().take(40)) }
            .take(5),
        hideOn = (key["hideOn"] as? JsonArray).orEmpty()
            .mapNotNull { (it as? JsonPrimitive)?.contentOrNull?.take(10) }
            .take(6),
        onWatch = key.flag("onWatch"),
        bar = barFeelOf(key["bar"]),
    )
}

/** What a key says now, and how: "On air", "Showing", "Muted"… Empty when it has no state. */
fun keyState(key: Key, state: JsonObject?): Pair<String, Tone> {
    // Its module or page is switched off on the PC (plans 6.35, 6.108): the key stays, and says so
    if (key.moduleOff.isNotEmpty()) return key.offSays.ifEmpty { "Module off" } to Tone.Off
    if (key.kind == "group") return "Folder" to Tone.Neutral
    if (key.kind == "steps") return "${key.steps} steps" to Tone.Neutral
    if (key.kind == "none") return "" to Tone.Neutral
    // The show's clocks, as the PC counts them: a plan key's part, a break's time left
    ((state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject)?.let { said ->
        val text = said.text("text")
        if (text != null) {
            return text to when (said.text("tone")) {
                "on" -> Tone.Ok
                "over" -> Tone.Live
                // Its app isn't open on the PC ("Open Teams"): dimmed
                "off" -> Tone.Off
                else -> Tone.Neutral
            }
        }
    }
    val connected = state?.text("obs") == "connected"
    if (key.needsObs && !connected) return "OBS is closed" to Tone.Off
    state ?: return "" to Tone.Neutral
    val said = actionState(key, state)
    // A key that takes turns says which tap is next when its action says nothing
    if (said.first.isEmpty() && key.ways.size > 1) return "${turnOf(key, state) + 1} of ${key.ways.size}" to Tone.Neutral
    return said
}

/** What a key's action says now, from OBS's state. */
private fun actionState(key: Key, state: JsonObject): Pair<String, Tone> {
    val live = state.flag("live")
    return when (key.kind) {
        "scene" -> if (key.scene != null && key.scene == state.text("scene")) {
            if (live) "On air" to Tone.Live else "Showing" to Tone.Ok
        } else if (key.scene != null && sceneMissing(key.scene, state)) {
            // A problem worth the corner mark (plan 5.14): OBS has no scene by that name
            SCENE_MISSING to Tone.Off
        } else {
            "" to Tone.Neutral
        }
        // The vertical stream's scene, from its own state (plan 6.33)
        "vertical.scene" -> {
            val vertical = state["vertical"] as? JsonObject
            if (vertical != null && key.vscene != null && key.vscene == vertical.text("scene")) {
                if (vertical.flag("live")) "On air" to Tone.Live else "Showing" to Tone.Ok
            } else {
                "" to Tone.Neutral
            }
        }
        // Push to talk: only what OBS says, never the finger on the key
        PUSH_TO_TALK -> when (sourceMuted(key.source, state)) {
            false -> "Talking…" to Tone.Live
            else -> "Hold to speak" to Tone.Neutral
        }
        HOLD_KEYS -> "Hold it down" to Tone.Neutral
        "mute", "unmute", "mute.toggle" -> when (sourceMuted(key.source, state)) {
            true -> "Muted" to Tone.Live
            false -> "On" to Tone.Ok
            null -> "" to Tone.Neutral
        }
        "record.start", "record.stop", "record.toggle" ->
            when {
                !state.flag("recording") -> "" to Tone.Neutral
                state.flag("recordPaused") -> "Paused" to Tone.Neutral
                else -> "Recording" to Tone.Live
            }
        "record.pause.toggle" -> if (state.flag("recordPaused")) "Paused" to Tone.Live else "" to Tone.Neutral
        "studio.toggle" -> if (state.flag("studio")) "On" to Tone.Ok else "" to Tone.Neutral
        "stream.start", "stream.stop" -> if (live) "Live" to Tone.Live else "" to Tone.Neutral
        else -> "" to Tone.Neutral
    }
}

/** A scene key's words when OBS has no scene by its name (plan 5.14). */
const val SCENE_MISSING = "Scene not in OBS"

/** OBS sent its scene list and the name isn't in it; no list, no claim (never guess). */
private fun sceneMissing(scene: String, state: JsonObject): Boolean {
    val scenes = (state["scenes"] as? JsonArray)?.mapNotNull { (it as? JsonPrimitive)?.contentOrNull } ?: return false
    return scenes.isNotEmpty() && scene !in scenes
}

/** Whether OBS says this source is muted: the mic and the sources OBS reports levels for. */
private fun sourceMuted(source: String?, state: JsonObject): Boolean? {
    source ?: return null
    if (state.text("micName") == source) return state.text("mic") == "muted"
    return (state["levels"] as? JsonArray).orEmpty()
        .mapNotNull { it as? JsonObject }
        .firstOrNull { it.text("name") == source }
        ?.let { (it["muted"] as? JsonPrimitive)?.booleanOrNull }
}

private fun JsonObject.text(name: String): String? = (this[name] as? JsonPrimitive)?.contentOrNull
private fun JsonObject.flag(name: String): Boolean = (this[name] as? JsonPrimitive)?.booleanOrNull ?: false

/**
 * How a key shows while Shift is on: its Shift job's name and icon, a plain tap (no long
 * press or two taps). A key with nothing on Shift shows as it is.
 */
fun shifted(key: Key): Key =
    if (key.shift == null) key
    else key.copy(label = key.shift, icon = key.shiftIcon, kind = "shift", scene = null, vscene = null, source = null, longPress = null, doubleTap = null, hold = false, steps = 0, iconOnly = false)

/** What the PC says this phone opens on (module 67). Its keys stay one tap away. */
sealed interface PhoneJob {
    data object Deck : PhoneJob
    data object Chat : PhoneJob
    data class Tally(val scene: String) : PhoneJob
    data class Sign(val words: String) : PhoneJob
    data object Clock : PhoneJob
    data object Helper : PhoneJob
    data object Talk : PhoneJob
}

/** A `job` message, or null when it isn't one this phone knows or is missing its part. */
fun phoneJobOf(message: JsonObject): PhoneJob? {
    fun part(name: String) = (message[name] as? JsonPrimitive)?.contentOrNull?.trim()?.takeIf { it.isNotEmpty() && it.length <= 100 }
    return when ((message["job"] as? JsonPrimitive)?.contentOrNull) {
        "deck" -> PhoneJob.Deck
        "chat" -> PhoneJob.Chat
        "clock" -> PhoneJob.Clock
        "helper" -> PhoneJob.Helper
        "talk" -> PhoneJob.Talk
        "tally" -> part("scene")?.let { PhoneJob.Tally(it) }
        "sign" -> part("sign")?.takeIf { it in dev.projectcontrol.deck.ui.DESK_SIGNS }?.let { PhoneJob.Sign(it) }
        else -> null
    }
}

/** A page's keys on this screen: on a tablet, in the tablet's own order when the PC set one. */
fun keysFor(keys: List<Key>, place: String, tabletOrder: List<String>): List<Key> =
    if (place != "tablet" || tabletOrder.isEmpty()) keys
    else keys.sortedBy { key -> tabletOrder.indexOf(key.id).let { if (it < 0) Int.MAX_VALUE else it } }
