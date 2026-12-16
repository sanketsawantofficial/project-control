// Editing with dials (module 58): drag along a level's dial to change it in steps (Fine 1,
// Normal 5, Fast 10), with a light tick per step. The new level goes to OBS when you let
// go, and the row shows OBS's own value once it confirms: never a guess.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.roundToInt

enum class DialStep(val words: String, val step: Int) { Fine("Fine", 1), Normal("Normal", 5), Fast("Fast", 10) }

/** How far a finger moves for one step, in dp. */
const val DIAL_DP_PER_STEP = 14f

/** The level a drag reaches: whole steps from where it started, 0 to 100. */
fun dialValue(start: Int, dragDp: Float, step: Int): Int =
    (start + (dragDp / DIAL_DP_PER_STEP).toInt() * step).coerceIn(0, 100)

/** The level a screen reader asks for, on a whole step, 0 to 100. */
fun dialStep(wanted: Float, step: Int): Int =
    ((wanted / step).roundToInt() * step).coerceIn(0, 100)

/** A strip to drag along. `onTick` on every step; `onSet` with the level when let go. */
@Composable
fun Dial(value: Int, step: Int, label: String, onTick: () -> Unit, onSet: (Int) -> Unit, modifier: Modifier = Modifier) {
    var target by remember { mutableStateOf<Int?>(null) }
    var dragged by remember { mutableStateOf(0f) }
    val density = LocalDensity.current.density
    Box(
        modifier
            .fillMaxWidth()
            .height(44.dp)
            .background(Midnight.surface2, RoundedCornerShape(22.dp))
            // TalkBack can't drag: it hears the level and sets it a step at a time (plan 8.29)
            .semantics {
                contentDescription = label
                stateDescription = "$value%"
                progressBarRangeInfo = ProgressBarRangeInfo(value.toFloat(), 0f..100f, steps = (100 / step - 1).coerceAtLeast(0))
                setProgress { wanted -> dialStep(wanted, step).let { if (it != value) onSet(it) }; true }
            }
            .pointerInput(value, step) {
                detectHorizontalDragGestures(
                    onDragStart = { dragged = 0f; target = value },
                    onDragEnd = { target?.let { if (it != value) onSet(it) }; target = null },
                    onDragCancel = { target = null },
                ) { _, amount ->
                    dragged += amount / density
                    val next = dialValue(value, dragged, step)
                    if (next != target) onTick()
                    target = next
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        BasicText(
            target?.let { "→ $it%" } ?: "‹  ${t("Drag")}  ›",
            style = TextStyle(fontFamily = AppFonts.sans, color = if (target != null) Midnight.text else Midnight.text3, fontSize = Type.body),
        )
    }
}
