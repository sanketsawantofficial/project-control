// Shared phone controls (plan 5.7): drawn once, used on every screen, sized from Tokens.kt.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** The stop a finger at `x` of `width` is nearest, of `count` stops. */
fun stopAt(x: Float, width: Float, count: Int): Int =
    if (count <= 1 || width <= 0f) 0 else ((x / width) * (count - 1) + 0.5f).toInt().coerceIn(0, count - 1)

/**
 * An A to A slider with a few stops (plan 6.9 and 5.7): a small A, the track with a dot per
 * stop, a big A. Tap a stop or drag along; screen readers can set it too.
 */
@Composable
fun StepSlider(stops: List<Int>, value: Int, label: String, words: @Composable (Int) -> String, onPick: (Int) -> Unit, modifier: Modifier = Modifier) {
    val at = stops.indexOf(value).coerceAtLeast(0)
    val said = t(label)
    val state = words(stops[at])
    Row(modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
        BasicText("A", style = TextRole.label)
        BoxWithConstraints(
            Modifier
                .weight(1f)
                .height(TapTarget)
                .semantics {
                    contentDescription = said
                    stateDescription = state
                    setProgress { target ->
                        val index = stopAt(target - stops.first(), (stops.last() - stops.first()).toFloat(), stops.size)
                        onPick(stops[index]); true
                    }
                }
                .pointerInput(stops, value) {
                    detectTapGestures { offset -> onPick(stops[stopAt(offset.x, size.width.toFloat(), stops.size)]) }
                }
                .pointerInput(stops, value) {
                    detectHorizontalDragGestures { change, _ ->
                        val next = stops[stopAt(change.position.x, size.width.toFloat(), stops.size)]
                        if (next != value) onPick(next)
                    }
                },
            contentAlignment = Alignment.CenterStart,
        ) {
            val thumb = 24.dp
            val span = maxWidth - thumb
            val step = if (stops.size > 1) span / (stops.size - 1) else span
            Box(Modifier.offset(x = thumb / 2).width(span).height(4.dp).background(Midnight.surface3, RoundedCornerShape(2.dp)))
            Box(Modifier.offset(x = thumb / 2).width(step * at).height(4.dp).background(Midnight.chosenFill, RoundedCornerShape(2.dp)))
            stops.indices.forEach { index ->
                Box(
                    Modifier
                        .offset(x = thumb / 2 + step * index - 3.dp)
                        .size(6.dp)
                        .background(if (index <= at) Midnight.chosenFill else Midnight.text3, CircleShape),
                )
            }
            Box(Modifier.offset(x = step * at).size(thumb).background(Midnight.text, CircleShape))
        }
        BasicText("A", style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.titleS, fontWeight = FontWeight.SemiBold))
    }
}

/**
 * What a screen reader says for this whole thing, in place of the words drawn in it: given
 * both, TalkBack reads the name twice ("BRB, BRB, button"; heard 23 Dec). Goes after
 * `clickable`, whose tap and role stay.
 */
internal fun Modifier.saysOnly(words: String, more: androidx.compose.ui.semantics.SemanticsPropertyReceiver.() -> Unit = {}): Modifier =
    clearAndSetSemantics { contentDescription = words; more() }

/** A square 44 dp button with a short word or sign (−, +), on a raised surface. */
@Composable
fun SquareButton(words: String, label: String, onClick: () -> Unit, chosen: Boolean = false) {
    val said = t(label)
    Box(
        Modifier
            .size(TapTarget)
            .background(if (chosen) Midnight.chosenFill else Midnight.surface3, Shapes.s)
            .clickable(role = Role.Button, onClick = onClick)
            .saysOnly(said),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(words, style = TextStyle(fontFamily = AppFonts.sans, color = if (chosen) Midnight.onChosen else Midnight.text, fontSize = Type.subtitle, fontWeight = FontWeight.SemiBold))
    }
}

/**
 * A setting that is on or off (plan 4.10): its name (and a line under it) on the left, the
 * switch on the right with its word, On or Off, so it never rests on colour alone. The
 * whole row is the target, at least 52 dp tall.
 */
@Composable
fun SwitchRow(words: String, on: Boolean, line: String? = null, onChange: (Boolean) -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .toggleable(value = on, role = Role.Switch, onValueChange = onChange),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        Column(Modifier.weight(1f)) {
            BasicText(t(words), style = TextRole.bodyL)
            if (line != null) BasicText(t(line), style = TextRole.label)
        }
        BasicText(t(if (on) "On" else "Off"), style = TextStyle(fontFamily = AppFonts.sans, color = if (on) Midnight.okText else Midnight.text2, fontSize = Type.label, fontWeight = FontWeight.SemiBold))
        Box(
            Modifier
                .size(width = 48.dp, height = 28.dp)
                .background(if (on) Midnight.chosenFill else Midnight.surface3, CircleShape)
                .padding(Space.x1),
            contentAlignment = if (on) Alignment.CenterEnd else Alignment.CenterStart,
        ) {
            Box(Modifier.size(20.dp).background(if (on) Midnight.onChosen else Midnight.text2, CircleShape))
        }
    }
}

/** A name shown for a moment under an icon-only button, after a long press (plan 4.9). */
@Composable
fun TipPopup(words: String) {
    androidx.compose.ui.window.Popup(
        alignment = Alignment.BottomCenter,
        offset = androidx.compose.ui.unit.IntOffset(0, with(androidx.compose.ui.platform.LocalDensity.current) { 52.dp.roundToPx() }),
    ) {
        BasicText(
            words,
            modifier = Modifier
                .background(Midnight.surface3, Shapes.s)
                .padding(horizontal = Space.x3, vertical = Space.x2),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.label, fontWeight = FontWeight.Medium),
        )
    }
}
