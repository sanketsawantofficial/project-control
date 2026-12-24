// Panic's sheet (module 46): each thing Panic hid, ticked only once OBS answered for it;
// Bring back one, Try again what didn't work, Undo all. And "Ask first", when the person
// turned it on in the PC's Settings (off by default: one tap hides).
package dev.projectcontrol.deck.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.BoxWithConstraints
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
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.platform.testTag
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
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.foundation.border
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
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

/** What Panic hid that nothing brought back yet: the strip over the keys names these. */
fun hiddenStill(items: List<PanicItem>): List<PanicItem> = items.filter { it.ok && !it.back }

/** The strip's words: "Still hidden: Mic, Camera". */
@Composable
fun stillHiddenWords(items: List<PanicItem>): String =
    t("Still hidden") + ": " + items.map { t(it.words) }.joinToString(", ")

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
    unreached: Boolean = false,
    onResend: () -> Unit = {},
) {
    // No answer in 5 seconds counts as not reached too: never a sheet that says Hiding… for ever
    var waitedOut by remember(items) { mutableStateOf(false) }
    LaunchedEffect(items) {
        if (items == null) {
            kotlinx.coroutines.delay(PANIC_WAIT_MS)
            waitedOut = true
        }
    }
    if (items == null && (unreached || waitedOut)) {
        PanicUnreached(onResend, onDone)
        return
    }
    val failed = items?.count { !it.ok } ?: 0
    val hidden: @Composable () -> Unit = {
        val title = when {
            items == null -> t("Hiding…")
            failed == 0 -> t("Hidden")
            else -> t("Some didn't hide")
        }
        // Said by itself as Hiding… turns into Hidden, or into what went wrong
        BasicText(title, Modifier.semantics { heading(); liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Assertive }, style = TextRole.pageTitle)
        items?.forEach { line ->
            val (mark, colour, status) = when {
                // Drawn marks, not typed ones (plan 5.21)
                line.back -> Triple("undo", Midnight.text2, t("Back"))
                line.ok -> Triple("check", Midnight.okText, t("Done"))
                else -> Triple("close", Midnight.warnText, t("Didn't work"))
            }
            Column(
                Modifier.fillMaxWidth().background(Midnight.surface1, Shapes.m).padding(Space.x4),
                verticalArrangement = Arrangement.spacedBy(Space.x2),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                    Icon(mark, colour, 24.dp)
                    Column(Modifier.weight(1f).semantics(mergeDescendants = true) {}) {
                        BasicText(t(line.words), style = TextRole.bodyL)
                        BasicText(status, style = TextStyle(fontFamily = AppFonts.sans, color = colour, fontSize = Type.body))
                    }
                    if (line.ok && !line.back) {
                        // A set width: the button fills only it, never the words beside it
                        Column(Modifier.width(136.dp)) { Button("Bring back", Midnight.surface3, Midnight.text, says = t("Bring back") + ": " + t(line.words)) { onBringBack(line.item) } }
                    }
                }
                if (!line.ok && line.problem != null) {
                    BasicText(line.problem, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.warnText, fontSize = Type.body, lineHeight = 20.sp))
                }
            }
        }
    }
    var sure by remember { mutableStateOf(false) }
    val buttons: @Composable () -> Unit = {
        if (failed > 0) Button("Try again", Midnight.panic, Color.White, onTryAgain)
        // Done keeps everything hidden, so it's the main button. Undo all puts it all back on
        // stream at once, so it asks first, in place of the buttons: a second tap brings it back.
        val canUndo = items != null && items.any { it.ok && !it.back }
        if (canUndo && sure) {
            BasicText(t("Put everything back on stream now?"), style = TextRole.bodyL)
            Button("Yes, undo all", Midnight.accent, Midnight.onAccent) { sure = false; onUndoAll() }
            Button("Keep it hidden", Midnight.surface2, Midnight.text) { sure = false }
        } else {
            Button("Done", Midnight.accent, Midnight.onAccent, onDone)
            if (canUndo) Button("Undo all", Midnight.surface2, Midnight.text) { sure = true }
        }
        if (live) HoldToEnd(onEndStream)
    }
    BoxWithConstraints(Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding()) {
        val gap = Arrangement.spacedBy(Space.x3)
        if (onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())) {
            // On its side the buttons stand beside the list, so none is below the edge (hand
            // test, 23 Dec: the Yes was)
            Row(Modifier.fillMaxSize().padding(horizontal = Space.x6), horizontalArrangement = Arrangement.spacedBy(Space.x6)) {
                Column(Modifier.weight(3f).fillMaxHeight().verticalScroll(rememberScrollState()).padding(vertical = Space.x4), verticalArrangement = gap) { hidden() }
                Column(Modifier.weight(2f).fillMaxHeight().verticalScroll(rememberScrollState()).padding(vertical = Space.x4), verticalArrangement = gap) { buttons() }
            }
        } else {
            Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Space.x6), verticalArrangement = gap) { hidden(); buttons() }
        }
    }
}

/** How long Panic's sheet waits for the PC before it says Panic didn't reach it. */
const val PANIC_WAIT_MS = 5_000L

/**
 * Panic didn't reach the PC (final design, "After Panic"): said in red, never a tick; Try
 * again sends it once more, and the PC's own Ctrl+Alt+P works without the phone.
 */
@Composable
fun PanicUnreached(onResend: () -> Unit, onClose: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
            Icon("close", Midnight.liveText, 28.dp)
            BasicText(
                t("Panic didn't reach the PC"),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.title, fontWeight = FontWeight.Bold),
                modifier = Modifier.semantics { liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Assertive },
            )
        }
        BasicText(t("Nothing was hidden. Check the PC is on and on the same Wi-Fi."), style = TextRole.bodyL)
        BasicText(t("On the PC, Ctrl+Alt+P runs Panic too."), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.body))
        Button("Try again", Midnight.panic, Color.White, onResend)
        Button("Close", Midnight.surface2, Midnight.text, onClose)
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
    Column(verticalArrangement = Arrangement.spacedBy(Space.x2)) {
        Box(
            Modifier
                .fillMaxWidth()
                .heightIn(min = 56.dp)
                .background(Midnight.surface2, Shapes.m)
                // Outlined in the live red, so it never reads as Done
                .border(1.dp, Midnight.live, Shapes.m)
                .saysOnly(words) {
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
            Box(Modifier.fillMaxWidth(fill).heightIn(min = 56.dp).background(Midnight.panic, Shapes.m))
            // In the middle, as every other button's words
            BasicText(words, Modifier.fillMaxWidth().padding(Space.x4), style = TextRole.heading.copy(color = if (fill > 0.5f) Color.White else Midnight.liveText, textAlign = TextAlign.Center))
        }
        BasicText(
            t("Keep your finger down until the bar fills. A quick tap does nothing. Panic is free, always."),
            style = TextRole.label,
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
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.spacedBy(Space.x3, Alignment.CenterVertically),
    ) {
        BasicText(t("Hide the stream now?"), style = TextRole.pageTitle)
        BasicText(t("Pick what to hide. One tap does it."), style = TextRole.mutedL)
        Button("Hide everything", Midnight.panic, Color.White, onHide)
        PANIC_PARTS.forEach { (part, label, hint) ->
            Row(
                Modifier.fillMaxWidth().heightIn(min = 56.dp)
                    .background(Midnight.surface2, Shapes.m)
                    .clickable(role = Role.Button) { onPart(part) }
                    .padding(horizontal = Space.x4, vertical = Space.x3),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column {
                    BasicText(t(label), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium))
                    BasicText(t(hint), style = TextRole.label)
                }
            }
        }
        Button("Cancel", Midnight.surface2, Midnight.text, onCancel)
    }
}

/**
 * After Panic (flow review item 45): a slim strip over the top of the keys names what's
 * still hidden, so a closed sheet never leaves the mic or camera off without a word.
 * Show opens Panic's sheet again, where Bring back and Undo all are.
 */
@Composable
internal fun StillHiddenStrip(items: List<PanicItem>, onShow: () -> Unit) {
    val words = stillHiddenWords(items)
    Row(
        Modifier
            .fillMaxWidth()
            .padding(top = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .padding(start = Space.x3, top = Space.x2, bottom = Space.x2, end = Space.x2)
            .testTag("still-hidden"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        Icon("eyeOff", Midnight.text2, 20.dp)
        BasicText(words, modifier = Modifier.weight(1f).semantics { liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Polite }, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium))
        val showWords = t("Show what Panic hid")
        AlertButton(t("Show"), Midnight.surface3, onShow, says = showWords)
    }
}

