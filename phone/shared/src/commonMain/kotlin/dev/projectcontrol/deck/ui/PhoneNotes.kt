// The notes at the top of the deck (final design): the mode the PC switched to by itself,
// "Make this phone faster?" once on a slow phone, and a newer version's What's new. None
// of them shows while live, but the mode banner, which says what just changed.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** A frame slower than this, three in a row, asks once whether to use Saver. */
const val SLOW_FRAME_MS = 24L

/** Whether the deck drew slowly: three frames in a row over [SLOW_FRAME_MS]. */
fun drewSlowly(framesMs: List<Long>): Boolean = framesMs.windowed(3).any { three -> three.all { it > SLOW_FRAME_MS } }

/** A newer version the PC found, and its first three changes. */
data class NewVersion(val version: String, val changes: List<String>)

/** The newer version in the PC's state, or null. */
fun newVersion(state: JsonObject?): NewVersion? {
    val update = state?.get("update") as? JsonObject ?: return null
    val version = (update["version"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotBlank() } ?: return null
    val changes = (update["changes"] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }.take(3)
    return NewVersion(version, changes)
}

/** What's new shows for a version this phone isn't on, until Later is pressed for it. */
fun showNewVersion(found: NewVersion?, mine: String, later: String): Boolean =
    found != null && found.version != mine && found.version != later

@Composable
fun TopNotes(
    state: JsonObject?,
    options: PhoneOptions,
    onOptions: (PhoneOptions) -> Unit,
    effects: Effects,
    onEffects: (Effects) -> Unit,
    modifier: Modifier = Modifier,
    /** The first cards are up (Try a key): the other notes wait, so they never cover it. */
    touring: Boolean = false,
) {
    val live = liveAny(state) || touring
    val about = LocalAbout.current
    var slow by remember { mutableStateOf(false) }
    // Suggest Saver once (final design): the first second of frames, while nothing asked yet
    LaunchedEffect(options.saverAsked, effects) {
        if (options.saverAsked || effects == Effects.Light) return@LaunchedEffect
        val frames = mutableListOf<Long>()
        var last = withFrameNanos { it }
        repeat(60) {
            val now = withFrameNanos { it }
            frames += (now - last) / 1_000_000
            last = now
        }
        slow = drewSlowly(frames)
    }
    val found = newVersion(state)
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
        ModeBanner(state)
        if (!live && slow && !options.saverAsked) {
            Note("phone-saver", t("Make this phone faster?"), listOf(t("The deck took a moment to draw. Saver turns off shadows and movement; taps, Panic and the mic are never slowed."))) {
                TourButton(t("Not now"), false) { onOptions(options.copy(saverAsked = true)) }
                TourButton(t("Use Saver"), true) {
                    onEffects(Effects.Light)
                    onOptions(options.copy(saverAsked = true))
                }
            }
        }
        if (!live && found != null && showNewVersion(found, about.version, options.laterVersion)) {
            Note("phone-new-version", t("Version") + " ${found.version} " + t("is out"), found.changes) {
                TourButton(t("Later"), false) { onOptions(options.copy(laterVersion = found.version)) }
                TourButton(t("Get it"), true) { about.onWhatsNew() }
            }
        }
    }
}

@Composable
private fun Note(tag: String, title: String, lines: List<String>, buttons: @Composable () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .padding(top = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .border(1.dp, Midnight.accent, Shapes.m)
            .padding(Space.x3)
            .testTag(tag),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        BasicText(title, style = TextRole.heading)
        lines.forEach { BasicText(it, style = TextRole.muted) }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.x2, Alignment.End)) { buttons() }
    }
}
