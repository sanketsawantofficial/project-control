// Skip for now (module 42): a look at what a deck is like before pairing. The keys are
// an example: they do nothing and say so, and Pair with your PC is always one tap away.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Page
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** The example keys: what a streaming deck often has. None of them runs anything. */
fun sampleKeys(): List<Key> = listOf(
    Key("sample-1", "Starting soon", "scene", "scene", needsObs = false, hold = false, scene = "Starting soon"),
    Key("sample-2", "Gameplay", "scene", "scene", needsObs = false, hold = false, scene = "Gameplay"),
    Key("sample-3", "Just chatting", "scene", "scene", needsObs = false, hold = false, scene = "Just chatting"),
    Key("sample-4", "Mic", "mic", "mute.toggle", needsObs = false, hold = false, source = "Mic"),
    Key("sample-5", "Clip", "scissors", "replay.save", needsObs = false, hold = false),
    Key("sample-6", "Mark", "bookmark", "mark", needsObs = false, hold = false),
    Key("sample-7", "Record", "record", "record.toggle", needsObs = false, hold = false),
    Key("sample-8", "Break", "coffee", "brb", needsObs = false, hold = false),
    Key("sample-9", "Camera", "camera", "source.toggle", needsObs = false, hold = false),
)

/** The example deck: those keys, and Panic in the bar as on every deck. */
fun sampleDeck(): Deck = Deck(
    id = "sample", name = "Streaming", decks = listOf("Streaming"),
    pages = listOf(Page("sample-page", "Main", sampleKeys())),
    bar = emptyList(), hasPanic = true, usesObs = true,
)

/** On air with Gameplay and the mic on: the picture a real deck shows while live. */
private val SAMPLE_STATE = buildJsonObject {
    put("obs", "connected")
    put("live", true)
    put("scene", "Gameplay")
    put("mic", "on")
    put("micName", "Mic")
}

/** What the example is, and what tapping one of its keys says, in the same place. */
const val SAMPLE_HINT = "Your keys show here once the phone is paired. These are an example: they do nothing."
const val SAMPLE_TAPPED = "This is an example key. Pair with your PC to use your own."

@Composable
fun SampleScreen(name: String, onPair: () -> Unit) {
    var tapped by remember { mutableStateOf(false) }
    val tap = { tapped = true }
    WordsAndButtons(
        Modifier.background(Midnight.bg).safeDrawingPadding().padding(Space.x6),
        buttons = {
            BottomBar(sampleDeck(), SAMPLE_STATE, canUndo = false, onPress = { tap() }, onMic = tap, onUndo = tap, onPanic = tap, rail = false)
            // One place for both sentences, two lines high from the start: a tap changes the
            // words and nothing on the page moves
            BasicText(
                t(if (tapped) SAMPLE_TAPPED else SAMPLE_HINT),
                Modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Polite },
                minLines = 2,
                style = TextRole.muted.copy(color = if (tapped) Midnight.text else Midnight.text2),
            )
            Button("Pair with your PC", Midnight.accent, Midnight.onAccent, onPair)
        },
    ) {
        BasicText(name, style = TextRole.muted)
        BasicText(t("A look around"), modifier = Modifier.padding(top = Space.x1, bottom = Space.x4), style = TextRole.pageTitle)
        Column(verticalArrangement = Arrangement.spacedBy(Space.x3)) {
            sampleKeys().chunked(SAMPLE_ACROSS).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                    row.forEach { key -> Column(Modifier.weight(1f)) { KeyTile(key, SAMPLE_STATE, { tap() }) } }
                    repeat(SAMPLE_ACROSS - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/** Three keys across, as on a phone held upright. */
private const val SAMPLE_ACROSS = 3
