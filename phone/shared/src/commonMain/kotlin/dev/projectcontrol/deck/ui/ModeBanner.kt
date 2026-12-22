// Modes (final design, "Phone: mode switched by itself"): when the PC switches mode by
// itself, a banner names the mode and why, with Stay on for the mode before. It stays
// 5 seconds, then shrinks to a small chip at the top that opens it again.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull

/** The mode the PC says is on: its name, why it came on (empty when picked by hand), the
 *  mode before by name and id, and the change's count. */
data class ModeNote(val name: String, val why: String, val before: String, val beforeId: String, val serial: Long, val offer: Boolean = false)

/** The mode in the PC's state, or null before the first change. */
fun modeNow(state: JsonObject?): ModeNote? {
    val mode = state?.get("mode") as? JsonObject ?: return null
    fun text(field: String) = (mode[field] as? JsonPrimitive)?.contentOrNull.orEmpty()
    return ModeNote(
        text("name"), text("why"), text("before"), text("beforeId"), (mode["serial"] as? JsonPrimitive)?.longOrNull ?: 0,
        // A call while live: the button switches to the mode offered, never back
        offer = (mode["offer"] as? JsonPrimitive)?.contentOrNull == "true",
    )
}

/** "Meetings mode", or "No mode" when a mode went off. */
fun modeTitle(note: ModeNote): String = if (note.name.isEmpty()) "No mode" else "${note.name} mode"

/** Stay on's words: "Stay on Streaming", or "Turn it off" when there was no mode before. */
fun stayWords(note: ModeNote): String = when {
    note.offer -> "Switch to ${note.before}"
    note.before.isEmpty() -> "Turn it off"
    else -> "Stay on ${note.before}"
}

/** Sends Stay on's pick (a mode's id, or "" for none) to the PC; the app provides it. */
val LocalModeStay = staticCompositionLocalOf<(String) -> Unit> { {} }

private val PILL = androidx.compose.foundation.shape.RoundedCornerShape(percent = 50)

/** How long the banner stays before it shrinks, in milliseconds. */
const val MODE_BANNER_MS = 5_000L

@Composable
fun ModeBanner(state: JsonObject?, modifier: Modifier = Modifier) {
    val note = modeNow(state) ?: return
    val stay = LocalModeStay.current
    // A change made by itself opens the banner; one picked by hand doesn't
    var open by remember(note.serial) { mutableStateOf(note.why.isNotEmpty()) }
    var gone by remember(note.serial) { mutableStateOf(false) }
    LaunchedEffect(note.serial, open) {
        if (open) {
            kotlinx.coroutines.delay(MODE_BANNER_MS)
            open = false
        }
    }
    if (gone || note.name.isEmpty() && !open) return
    if (!open) {
        // Shrunk: a small chip at the top that opens the banner again
        Row(modifier.padding(top = Space.x1), horizontalArrangement = Arrangement.Center) {
            BasicText(
                t(modeTitle(note)),
                modifier = Modifier
                    .background(Midnight.surface2, PILL)
                    .border(1.dp, Midnight.line2, PILL)
                    .clickable { open = true }
                    .heightIn(min = 32.dp)
                    .padding(horizontal = Space.x3, vertical = Space.x1)
                    .testTag("mode-chip"),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.label),
            )
        }
        return
    }
    val said = t(modeTitle(note)) + (if (note.why.isNotEmpty()) ". " + t(note.why) else "")
    Row(
        modifier
            .fillMaxWidth()
            .padding(top = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .border(1.dp, Midnight.accent, Shapes.m)
            .semantics(mergeDescendants = false) { contentDescription = said; liveRegion = LiveRegionMode.Polite }
            .padding(start = Space.x3, top = Space.x2, bottom = Space.x2, end = Space.x2)
            .testTag("mode-banner"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        Column(Modifier.weight(1f)) {
            BasicText(t(modeTitle(note)), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.SemiBold))
            if (note.why.isNotEmpty()) BasicText(t(note.why), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.label))
        }
        AlertButton(t(stayWords(note)), Midnight.surface3, onClick = {
            stay(note.beforeId)
            gone = true
        })
    }
}
