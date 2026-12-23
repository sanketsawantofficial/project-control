// The phone's quick buttons outside the app (module 53): Quick Settings tiles and the
// notification while live. What each says, from what the PC last confirmed; never a guess.
package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import dev.projectcontrol.deck.model.showsOn

/** The tiles. Panic, Focus and Desk sign open the app: Panic asks there first, always. */
enum class Tile(val words: String) {
    Panic("Panic"),
    Clip("Save clip"),
    MuteEverywhere("Mute everywhere"),
    Focus("Focus"),
    DeskSign("Desk sign"),
    Mark("Mark"),
    NextSong("Next song"),
}

/** How a tile looks: its label, the small line under it, whether it can be used now, and
 *  whether it's lit. */
data class TileLook(val label: String, val subtitle: String, val usable: Boolean, val on: Boolean)

/** The desk sign a tile puts up: the first one; a second tap takes it down. */
const val TILE_SIGN = "In a meeting"

/** Minutes of focus a tile starts. */
const val TILE_FOCUS = 25

/** `paired`: this phone has a PC. A tap then reaches it first, so with the app closed the
 *  tile still works; it only says Not connected with no PC to reach. */
fun tileLook(tile: Tile, connected: Boolean, focusRunning: Boolean, deskSign: String?, paired: Boolean = false): TileLook = when (tile) {
    // These need the PC: with no link they say so, never the last thing they knew
    Tile.Panic, Tile.Clip, Tile.MuteEverywhere, Tile.Mark, Tile.NextSong ->
        if (connected) TileLook(tile.words, if (tile == Tile.Panic) "Asks first" else "", usable = true, on = false)
        else if (paired) TileLook(tile.words, if (tile == Tile.Panic) "Asks first" else TILE_READY, usable = true, on = false)
        else TileLook(tile.words, "Not connected", usable = false, on = false)
    // These are the phone's own: they work without the PC
    Tile.Focus -> TileLook(tile.words, if (focusRunning) "Running" else "$TILE_FOCUS min", usable = true, on = focusRunning)
    Tile.DeskSign -> TileLook(tile.words, deskSign ?: "Off", usable = true, on = deskSign != null)
}

/** The notification while live: its title and line. With no link it says Not connected,
 *  never the mic or air state it last heard. */
fun liveNotice(connected: Boolean, state: JsonObject?, warning: String? = null): Pair<String, String> {
    if (!connected || state == null) return "Not connected" to "Trying to reach your PC"
    // Mic Guard's words first, as the PC sent them
    if (warning != null) return "Mic Guard" to warning
    val obs = (state["obs"] as? JsonPrimitive)?.contentOrNull == "connected"
    if (!obs) return "OBS is closed" to "Your phone is connected to your PC"
    val title = if (onAir(state, false) || onAir(state, true)) "On air" else "Off air"
    val micName = (state["micName"] as? JsonPrimitive)?.contentOrNull
    val mic = (state["mic"] as? JsonPrimitive)?.contentOrNull
    val line = when {
        micName == null || mic == null -> "No mic found in OBS"
        mic == "muted" -> "Mic muted"
        else -> "Mic on"
    }
    return title to line
}

/** OBS's mic: muted (true), on (false), or null when OBS isn't there or has no mic. The
 *  notification's Mute or Unmute follows this, not the line it shows. */
fun micMuted(state: JsonObject?): Boolean? {
    if (state == null || (state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return null
    if ((state["micName"] as? JsonPrimitive)?.contentOrNull == null) return null
    return when ((state["mic"] as? JsonPrimitive)?.contentOrNull) {
        "muted" -> true
        null -> null
        else -> false
    }
}

/** A widget or a tile with the app closed: the link is closed too, and a tap opens it. */
const val TAP_REACHES = "A tap reaches your PC"

/** The same on a tile, whose line has room for two or three short words. */
const val TILE_READY = "Tap to use"

/** How long a tap from outside the app waits for the PC, and how long the link then stays:
 *  long enough to press again (Mute, then Unmute), short enough to cost no battery. */
const val REACH_MS = 8000L
const val REACHED_STAYS_MS = 30_000L

/** The notification and its background link start once OBS says live. */
fun startsBackgroundLink(connected: Boolean, state: JsonObject?): Boolean =
    connected && state != null && (onAir(state, false) || onAir(state, true))

/** When the phone asks for notifications: the deck is open and the PC says nothing is on air,
 *  so the box never lands on the keys and Panic as a stream starts, nor on the first look round. */
fun calmToAsk(deckOpen: Boolean, state: JsonObject?, touring: Boolean = false): Boolean =
    !touring && deckOpen && state != null && !onAir(state, false) && !onAir(state, true)

/** They end once the PC says the stream is over. A lost link doesn't end them: the phone
 *  keeps trying to reach the PC, and says Not connected meanwhile. */
fun endsBackgroundLink(connected: Boolean, state: JsonObject?): Boolean =
    connected && state != null && !(onAir(state, false) || onAir(state, true))

/** The home screen widget: its two lines, and whether its Save clip and Mute everywhere
 *  buttons show. With no link it says Not connected and offers only Open: it never shows
 *  the last state it heard. */
data class WidgetLook(val title: String, val line: String, val buttons: Boolean)

fun widgetLook(connected: Boolean, state: JsonObject?, warning: String? = null, paired: Boolean = false): WidgetLook {
    if (!connected || state == null) {
        return if (paired) WidgetLook("Not connected now", TAP_REACHES, buttons = true) else WidgetLook("Not connected", "Open the app to connect", buttons = false)
    }
    val (title, line) = liveNotice(true, state, warning)
    return WidgetLook(title, line, buttons = true)
}

/** The mic widget (2×2, final design): the mic as OBS confirmed it, and its button's word
 *  (Mute or Unmute), or none when there's nothing to press. Open always shows. */
data class MicWidgetLook(val line: String, val button: String?)

fun micWidgetLook(connected: Boolean, state: JsonObject?, paired: Boolean = false): MicWidgetLook {
    // Out of touch it doesn't know the mic, so its button only ever mutes: never unmutes by surprise
    if (!connected || state == null) return if (paired) MicWidgetLook(TAP_REACHES, "Mute") else MicWidgetLook("Not connected", null)
    if ((state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return MicWidgetLook("OBS is closed", null)
    return when (micMuted(state)) {
        true -> MicWidgetLook("Mic muted", "Unmute")
        false -> MicWidgetLook("Mic on", "Mute")
        null -> MicWidgetLook("No mic found in OBS", null)
    }
}

/** How many keys the Four keys widget holds (the PC's deck::WIDGET_KEYS). */
const val WIDGET_KEYS = 4

/**
 * The Four keys widget's keys (final design): the first four of the deck, page by page,
 * that show on Widgets (the PC key menu's Show on) and that one tap runs. Never folders,
 * keys held to use, bars, number keys or keys whose module is off: those need the app.
 */
fun widgetKeys(deck: dev.projectcontrol.deck.model.Deck?): List<dev.projectcontrol.deck.model.Key> =
    deck?.pages.orEmpty().flatMap { it.keys }.filter { key ->
        key.kind != "group" && key.kind != "none" && key.pages.isEmpty() && !key.hold &&
            !isNumberKey(key.kind) && key.kind !in SLIDER_KINDS && key.moduleOff.isEmpty() &&
            key.showsOn("widgets")
    }.take(WIDGET_KEYS)

/** The health line widget (4×1): one line and whether it's a warning. The stream's own
 *  warnings first, as the PC sent them; with no link it says Not connected. */
data class HealthLine(val words: String, val warning: Boolean)

fun healthLine(connected: Boolean, state: JsonObject?, alerts: Map<String, String>): HealthLine {
    if (!connected || state == null) return HealthLine("Not connected", false)
    if ((state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return HealthLine("OBS is closed", false)
    if (!liveAny(state)) return HealthLine("Off air", false)
    val warning = streamAlerts(alerts).firstOrNull()?.second
    return if (warning != null) HealthLine(warning, true) else HealthLine("Stream looks healthy", false)
}

/** How long the stream has been on air, in seconds, from when the PC says it started and
 *  the phone's clock now; null off air. The widget's clock counts on from there. */
fun widgetLiveSeconds(state: JsonObject?, nowSeconds: Long): Long? {
    if (state == null || !liveAny(state)) return null
    val since = (state["liveAnySince"] as? JsonPrimitive)?.contentOrNull?.toDoubleOrNull()
        ?: (state["liveSince"] as? JsonPrimitive)?.contentOrNull?.toDoubleOrNull()
        ?: return null
    return (nowSeconds - since.toLong()).coerceAtLeast(0)
}
