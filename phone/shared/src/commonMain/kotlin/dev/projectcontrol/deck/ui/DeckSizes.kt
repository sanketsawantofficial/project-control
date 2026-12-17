// How big the deck's keys are, and its top line in words (moved out of DeckScreen.kt).
package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

/**
 * How big keys are (Look). Large and Medium keep keys at least 96 dp tall; Small and List
 * fit more keys, at least 56 dp (CLAUDE.md).
 */
enum class KeySize(val words: String, val columnWidth: Int, val height: Int) {
    Large("Large", 140, 112),
    Medium("Medium", 104, 96),
    Small("Small", 72, 56),
    List("List", 600, 56),
}

/** How many keys fit across `width` dp at a key size: Compose's own rule for an
 *  adaptive grid with the deck's 10 dp gaps. A 360 dp phone (336 dp inside the
 *  margins) gets 2 Large, 3 Medium or 4 Small keys. */
fun columnsFor(width: Int, size: KeySize): Int = maxOf(1, (width + KEY_GAP) / (size.columnWidth + KEY_GAP))

const val KEY_GAP = 10

/**
 * Any stream on air (plan 6.68): OBS's own or the vertical one. A PC from before sends
 * only `live`, OBS's own stream.
 */
fun liveAny(state: JsonObject?): Boolean =
    (state?.get("liveAny") as? JsonPrimitive)?.booleanOrNull ?: ((state?.get("live") as? JsonPrimitive)?.booleanOrNull == true)

/** What to do when OBS is closed (plan 6.95), the steps the PC's connection check gives. */
const val obsClosedHelp = "Open OBS on your PC. In OBS, Tools › WebSocket Server Settings: turn on the server. If it asks for a password, type it in the PC app's Settings › OBS Studio."

/** The top line: what's on air and whether OBS is there, in words. */
fun statusWords(state: JsonObject?): String {
    // A deck for work only never looks for OBS: no word about it
    if ((state?.get("usesObs") as? JsonPrimitive)?.booleanOrNull == false) return "Your PC is connected"
    if (state == null || (state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return "OBS is closed"
    val scene = (state["scene"] as? JsonPrimitive)?.contentOrNull.orEmpty()
    val live = (state["live"] as? JsonPrimitive)?.booleanOrNull == true
    val verticalScene = ((state["vertical"] as? JsonObject)?.get("scene") as? JsonPrimitive)?.contentOrNull.orEmpty()
    return when {
        live && scene.isNotEmpty() -> "On air: $scene"
        live -> "On air"
        // Only the vertical stream is live: on air all the same, with its scene
        liveAny(state) && verticalScene.isNotEmpty() -> "On air (vertical): $verticalScene"
        liveAny(state) -> "On air (vertical)"
        scene.isNotEmpty() -> "Off air: $scene"
        else -> "Off air"
    }
}
