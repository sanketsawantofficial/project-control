// Panic's sheet (module 46): each thing Panic hid, ticked only once OBS answered for it;
// Bring back one, Try again what didn't work, Undo all. And "Ask first", when the person
// turned it on in the PC's Settings (off by default: one tap hides).
package dev.projectcontrol.deck.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

/** One line of Panic's sheet, as the PC sent it (pc/core/src/runner.rs). */
data class PanicItem(
    val item: Int,
    val words: String,
    /** OBS answered that it's done. Until then the line says Hiding…. */
    val ok: Boolean,
    val problem: String? = null,
    /** Brought back on its own. */
    val back: Boolean = false,
)

/** The sheet's lines from a Panic `ack`; `null` if it has none (an older PC). */
fun readPanicItems(ack: JsonObject): List<PanicItem>? = (ack["items"] as? JsonArray)?.mapNotNull { element ->
    val line = element as? JsonObject ?: return@mapNotNull null
    PanicItem(
        item = (line["item"] as? JsonPrimitive)?.intOrNull ?: return@mapNotNull null,
        words = (line["words"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
        ok = (line["ok"] as? JsonPrimitive)?.booleanOrNull == true,
        problem = (line["problem"] as? JsonPrimitive)?.contentOrNull,
    )
}

/** The lines a Try again sends: those OBS said no to. */
fun failedItems(items: List<PanicItem>): List<Int> = items.filter { !it.ok }.map { it.item }

/** Put a Try again's lines over the sheet's. */
fun mergePanicItems(sheet: List<PanicItem>, again: List<PanicItem>): List<PanicItem> =
    sheet.map { line -> again.firstOrNull { it.item == line.item } ?: line }

/**
 * `items` is null while the PC hasn't answered yet: then the sheet says Hiding…, and never
 * ticks anything from the tap alone.
 */
@Composable
fun PanicSheet(
    items: List<PanicItem>?,
    onBringBack: (Int) -> Unit,
    onTryAgain: () -> Unit,
    onUndoAll: () -> Unit,
    onDone: () -> Unit,
    live: Boolean = false,
    onEndStream: () -> Unit = {},
) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        val failed = items?.count { !it.ok } ?: 0
        val title = when {
            items == null -> t("Hiding…")
            failed == 0 -> t("Hidden")
            else -> t("Some didn't hide")
        }
        BasicText(title, style = TextStyle(color = Midnight.text, fontSize = Type.titleL, fontWeight = FontWeight.SemiBold))
        items?.forEach { line ->
            val (mark, colour, status) = when {
                line.back -> Triple("↩", Midnight.text2, t("Back"))
                line.ok -> Triple("✓", Midnight.okText, t("Done"))
                else -> Triple("✗", Midnight.liveText, t("Didn't work"))
            }
            Column(
                Modifier.fillMaxWidth().background(Midnight.surface1, RoundedCornerShape(Radius.m)).padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    BasicText(mark, style = TextStyle(color = colour, fontSize = Type.titleS, fontWeight = FontWeight.Bold))
                    Column(Modifier.weight(1f)) {
                        BasicText(t(line.words), style = TextStyle(color = Midnight.text, fontSize = Type.bodyL))
                        BasicText(status, style = TextStyle(color = colour, fontSize = Type.body))
                    }
                    if (line.ok && !line.back) {
                        // A set width: the button fills only it, never the words beside it
                        Column(Modifier.width(136.dp)) { Button("Bring back", Midnight.surface3, Midnight.text) { onBringBack(line.item) } }
                    }
                }
                if (!line.ok && line.problem != null) {
                    BasicText(line.problem, style = TextStyle(color = Midnight.liveText, fontSize = Type.body, lineHeight = 20.sp))
                }
            }
        }
        if (failed > 0) Button("Try again", Midnight.live, Color.White, onTryAgain)
        if (items != null && items.any { it.ok && !it.back }) Button("Undo all", Midnight.surface2, Midnight.text, onUndoAll)
        Button("Done", Midnight.surface2, Midnight.text, onDone)
        if (live) HoldToEnd(onEndStream)
    }
}

/** How long the finger stays down before the stream ends. */
const val END_HOLD_MS = 1500L

/**
 * "Hold to end the stream": the bar fills while the finger stays down and the stream ends
 * only when it's full. A quick tap does nothing; lifting early empties it.
 */
@Composable
fun HoldToEnd(onEnd: () -> Unit) {
    var holding by remember { mutableStateOf(false) }
    val fill by animateFloatAsState(
        if (holding) 1f else 0f,
        animationSpec = tween(if (holding) END_HOLD_MS.toInt() else 150, easing = LinearEasing),
        label = "hold",
    )
    LaunchedEffect(holding) {
        if (holding) {
            kotlinx.coroutines.delay(END_HOLD_MS)
            if (holding) {
                holding = false
                onEnd()
            }
        }
    }
    val words = t("Hold to end the stream")
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(
            Modifier
                .fillMaxWidth()
                .heightIn(min = 56.dp)
                .background(Midnight.surface2, RoundedCornerShape(Radius.m))
                .semantics {
                    contentDescription = words
                    customActions = listOf(CustomAccessibilityAction(words) { onEnd(); true })
                }
                .pointerInput(Unit) {
                    detectTapGestures(onPress = {
                        holding = true
                        tryAwaitRelease()
                        holding = false
                    })
                },
            contentAlignment = Alignment.CenterStart,
        ) {
            Box(Modifier.fillMaxWidth(fill).heightIn(min = 56.dp).background(Midnight.live, RoundedCornerShape(Radius.m)))
            BasicText(words, Modifier.padding(16.dp), style = TextStyle(color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold))
        }
        BasicText(
            t("Keep your finger down until the bar fills. A quick tap does nothing. Panic is free, always."),
            style = TextStyle(color = Midnight.text2, fontSize = Type.label),
        )
    }
}

/** The parts of Panic a phone can pick when Panic asks first: what the PC calls each. */
val PANIC_PARTS = listOf(
    Triple("mic", "Mute mic", "Only the mic"),
    Triple("camera", "Hide camera", "Only the camera"),
    Triple("scene", "Switch to BRB", "Your safe scene"),
    Triple("sound", "Mute all sound", "Mic, desktop, music"),
)

/**
 * Panic asks first (only when the person turned that on in the PC's Settings): hide
 * everything, or one part of it. Each part is one of Panic's own steps on the PC.
 */
@Composable
fun PanicAsk(onHide: () -> Unit, onCancel: () -> Unit, onPart: (String) -> Unit = {}) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
    ) {
        BasicText(t("Hide the stream now?"), style = TextStyle(color = Midnight.text, fontSize = Type.titleL, fontWeight = FontWeight.SemiBold))
        BasicText(t("Pick what to hide. One tap does it."), style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL))
        Button("Hide everything", Midnight.live, Color.White, onHide)
        PANIC_PARTS.forEach { (part, label, hint) ->
            Row(
                Modifier.fillMaxWidth().heightIn(min = 56.dp)
                    .background(Midnight.surface2, RoundedCornerShape(Radius.m))
                    .clickable(role = Role.Button) { onPart(part) }
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column {
                    BasicText(t(label), style = TextStyle(color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium))
                    BasicText(t(hint), style = TextStyle(color = Midnight.text2, fontSize = Type.label))
                }
            }
        }
        Button("Cancel", Midnight.surface2, Midnight.text, onCancel)
    }
}
