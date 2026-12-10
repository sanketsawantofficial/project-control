// Work deck (module 57): the focus ring. A block of 25 or 50 minutes counts down as a ring;
// when it ends, "Done?" asks once, quietly (no sound, no buzz): a 5-minute break, another
// block, or finish. All on this phone.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** Focus blocks, in minutes, and the break between them. */
val FOCUS_BLOCKS = listOf(25, 50)
const val BREAK_MINUTES = 5

/** A block running now: focus or a break, its minutes, when it started (ms, this phone). */
data class FocusRun(val minutes: Int, val startedAt: Long, val isBreak: Boolean = false)

fun focusLeft(run: FocusRun, now: Long): Long = run.minutes * 60_000L - (now - run.startedAt)

/** How much of the ring is still to go, 1 at the start to 0 at the end. */
fun focusFraction(run: FocusRun, now: Long): Float =
    (focusLeft(run, now).toFloat() / (run.minutes * 60_000L)).coerceIn(0f, 1f)

@Composable
fun FocusPage(
    run: FocusRun?,
    now: Long,
    askDone: Boolean,
    onStart: (Int) -> Unit,
    onBreak: () -> Unit,
    onStop: () -> Unit,
    modifier: Modifier,
    signFollows: Boolean = false,
    onSignFollows: (Boolean) -> Unit = {},
) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if (askDone) {
            BasicText(t("Done?"), style = TextStyle(color = Midnight.text, fontSize = Type.title, fontWeight = FontWeight.SemiBold))
            BasicText(t("Your block is over."), style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL))
            FocusButton(t("Take a 5-minute break"), true, onBreak)
            FOCUS_BLOCKS.forEach { minutes -> FocusButton(t("Another block") + " · $minutes min", false) { onStart(minutes) } }
            FocusButton(t("Finish"), false, onStop)
        } else if (run != null) {
            val left = focusLeft(run, now)
            val fraction = focusFraction(run, now)
            Box(Modifier.size(220.dp).semantics { contentDescription = leftWords(left) }, contentAlignment = Alignment.Center) {
                Canvas(Modifier.size(220.dp)) {
                    val stroke = Stroke(width = 18.dp.toPx(), cap = StrokeCap.Round)
                    drawArc(Midnight.surface3, -90f, 360f, false, style = stroke)
                    drawArc(if (run.isBreak) Midnight.ok else Midnight.accent, -90f, 360f * fraction, false, style = stroke)
                }
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    BasicText(t(if (run.isBreak) "Break" else "Focus"), style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL))
                    BasicText(leftWords(left.coerceAtLeast(0)), style = TextStyle(color = Midnight.text, fontSize = Type.display, fontWeight = FontWeight.Bold))
                }
            }
            FocusButton(t("Stop"), false, onStop)
        } else {
            BasicText(t("Focus: a ring counts down your block; when it ends it asks Done?, quietly."), style = TextStyle(color = Midnight.text2, fontSize = Type.bodyL))
            FOCUS_BLOCKS.forEach { minutes -> FocusButton(t("Focus") + " · $minutes min", minutes == FOCUS_BLOCKS.first()) { onStart(minutes) } }
            SignFollows(signFollows, onSignFollows)
        }
    }
}

/** The desk sign phone says Focus while a block runs and Free after it: a choice, off at first. */
@Composable
private fun SignFollows(on: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .toggleable(value = on, role = Role.Switch, onValueChange = onChange)
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            BasicText(t("Desk sign follows focus"), style = TextStyle(color = Midnight.text, fontSize = Type.bodyL))
            BasicText(t("Focus while a block runs, Free after it."), style = TextStyle(color = Midnight.text2, fontSize = Type.label))
        }
        BasicText(
            t(if (on) "On" else "Off"),
            style = TextStyle(color = if (on) Midnight.bg else Midnight.text2, fontSize = Type.body, fontWeight = FontWeight.Medium),
            modifier = Modifier.background(if (on) Midnight.accent else Midnight.surface3, RoundedCornerShape(Radius.m)).padding(horizontal = 12.dp, vertical = 6.dp),
        )
    }
}

@Composable
private fun FocusButton(words: String, main: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(color = if (main) Midnight.bg else Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium),
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(if (main) Midnight.accent else Midnight.surface3, RoundedCornerShape(Radius.m))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(16.dp),
    )
}
