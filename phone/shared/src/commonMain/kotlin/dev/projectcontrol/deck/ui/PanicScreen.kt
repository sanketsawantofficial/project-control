// Panic's sheet (module 46): each thing Panic hid, ticked only once OBS answered for it;
// Bring back one, Try again what didn't work, Undo all. And "Ask first", when the person
// turned it on in the PC's Settings (off by default: one tap hides).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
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
        BasicText(title, style = TextStyle(color = Midnight.text, fontSize = 26.sp, fontWeight = FontWeight.SemiBold))
        items?.forEach { line ->
            val (mark, colour, status) = when {
                line.back -> Triple("↩", Midnight.text2, t("Back"))
                line.ok -> Triple("✓", Midnight.okText, t("Done"))
                else -> Triple("✗", Midnight.liveText, t("Didn't work"))
            }
            Column(
                Modifier.fillMaxWidth().background(Midnight.surface1, RoundedCornerShape(14.dp)).padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    BasicText(mark, style = TextStyle(color = colour, fontSize = 20.sp, fontWeight = FontWeight.Bold))
                    Column(Modifier.weight(1f)) {
                        BasicText(t(line.words), style = TextStyle(color = Midnight.text, fontSize = 16.sp))
                        BasicText(status, style = TextStyle(color = colour, fontSize = 14.sp))
                    }
                    if (line.ok && !line.back) {
                        Column(Modifier.widthIn(min = 120.dp)) { Button("Bring back", Midnight.surface3, Midnight.text) { onBringBack(line.item) } }
                    }
                }
                if (!line.ok && line.problem != null) {
                    BasicText(line.problem, style = TextStyle(color = Midnight.liveText, fontSize = 14.sp, lineHeight = 20.sp))
                }
            }
        }
        if (failed > 0) Button("Try again", Midnight.live, Color.White, onTryAgain)
        if (items != null && items.any { it.ok && !it.back }) Button("Undo all", Midnight.surface2, Midnight.text, onUndoAll)
        Button("Done", Midnight.surface2, Midnight.text, onDone)
    }
}

/** "Hide the stream now?", only when the person asked for it in the PC's Settings. */
@Composable
fun PanicAsk(onHide: () -> Unit, onCancel: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
    ) {
        BasicText(t("Hide the stream now?"), style = TextStyle(color = Midnight.text, fontSize = 26.sp, fontWeight = FontWeight.SemiBold))
        Button("Hide it", Midnight.live, Color.White, onHide)
        Button("Cancel", Midnight.surface2, Midnight.text, onCancel)
    }
}
