// Skip for now (module 42): a look at what a deck is like before pairing. The keys are
// an example: they do nothing and say so, and Pair with your PC is always one tap away.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.model.Key

/** The example keys: what a streaming deck often has. None of them runs anything. */
fun sampleKeys(): List<Key> = listOf(
    Key("sample-1", "Starting soon", "scene", "scene", needsObs = false, hold = false),
    Key("sample-2", "Gaming", "scene", "scene", needsObs = false, hold = false),
    Key("sample-3", "Be right back", "scene", "scene", needsObs = false, hold = false),
    Key("sample-4", "Mic", "mic", "mute.toggle", needsObs = false, hold = false),
    Key("sample-5", "Camera", "camera", "source.toggle", needsObs = false, hold = false),
    Key("sample-6", "Save a clip", "scissors", "replay.save", needsObs = false, hold = false),
)

/** What tapping an example key says. */
const val SAMPLE_TAPPED = "This is an example key. Pair with your PC to use your own."

@Composable
fun SampleScreen(name: String, onPair: () -> Unit) {
    var tapped by remember { mutableStateOf(false) }
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        BasicText(name, style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL))
        BasicText(t("A look around"), style = TextStyle(color = Midnight.text, fontSize = Type.titleL, fontWeight = FontWeight.SemiBold))
        BasicText(
            t("Your keys show here once the phone is paired. These are an example: they do nothing."),
            style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL, lineHeight = 24.sp),
        )
        sampleKeys().chunked(2).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                row.forEach { key ->
                    Column(Modifier.weight(1f)) { KeyTile(key, null, { tapped = true }) }
                }
                if (row.size == 1) Spacer(Modifier.weight(1f))
            }
        }
        if (tapped) {
            BasicText(
                t(SAMPLE_TAPPED),
                Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                style = TextStyle(color = Midnight.text, fontSize = Type.bodyL),
            )
        }
        Button("Pair with your PC", Midnight.accent, Color.White, onPair)
    }
}
