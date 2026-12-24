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
import androidx.compose.foundation.border
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** Focus blocks, in minutes, and the break between them. */
val FOCUS_BLOCKS = listOf(25, 50)
const val BREAK_MINUTES = 5

/**
 * A block running now: focus or a break, its minutes, when it started (ms, this phone),
 * and, while a call on the PC holds it (final design, "Focus, desk sign and reminders"),
 * how much was left when the call started.
 */
data class FocusRun(val minutes: Int, val startedAt: Long, val isBreak: Boolean = false, val pausedLeft: Long? = null)

fun focusLeft(run: FocusRun, now: Long): Long = run.pausedLeft ?: (run.minutes * 60_000L - (now - run.startedAt))

/**
 * A call starts during focus: focus pauses, and comes back where it was once the call
 * ends. A break isn't paused.
 */
fun focusForCall(run: FocusRun, inCall: Boolean, now: Long): FocusRun = when {
    run.isBreak -> run
    inCall && run.pausedLeft == null -> run.copy(pausedLeft = focusLeft(run, now))
    !inCall && run.pausedLeft != null -> FocusRun(run.minutes, now - (run.minutes * 60_000L - run.pausedLeft), false, null)
    else -> run
}

/** A reminder by the clock (final design): a time of day, in minutes from midnight, and what it says. */
data class ClockReminder(val at: Int, val words: String)

/** The most reminders by the clock a phone keeps. */
const val MAX_CLOCK_REMINDERS = 8

/** How this phone writes the time: 15:30 or 3:30 PM. The Android app sets it from the phone's
 *  own clock setting each time it comes to the front. */
object PhoneClock {
    var twentyFour by mutableStateOf(true)
}

/** "15:30", "9:05", "3:30 PM" or "3 pm" as minutes from midnight; null for anything else. */
fun parseClock(text: String): Int? {
    val typed = text.trim().lowercase()
    val afternoon = if (typed.endsWith("pm")) true else if (typed.endsWith("am")) false else null
    val digits = if (afternoon == null) typed else typed.dropLast(2).trim()
    val parts = digits.split(':', '.')
    val hour = parts[0].toIntOrNull() ?: return null
    val minute = when {
        parts.size == 2 && parts[1].length == 2 -> parts[1].toIntOrNull() ?: return null
        parts.size == 1 && afternoon != null -> 0
        else -> return null
    }
    if (minute !in 0..59) return null
    if (afternoon == null) return if (hour in 0..23) hour * 60 + minute else null
    if (hour !in 1..12) return null
    return (hour % 12 + if (afternoon) 12 else 0) * 60 + minute
}

/** Minutes from midnight as the phone shows them: "15:30", or "3:30 PM". */
fun clockWords(at: Int, twentyFour: Boolean = PhoneClock.twentyFour): String {
    val minutes = (at % 60).toString().padStart(2, '0')
    if (twentyFour) return "${at / 60}:$minutes"
    return "${(at / 60 + 11) % 12 + 1}:$minutes ${if (at < 12 * 60) "AM" else "PM"}"
}

fun encodeClockReminders(list: List<ClockReminder>): String =
    list.joinToString("\n") { "${it.at}|${it.words.replace('\n', ' ')}" }

fun decodeClockReminders(text: String?): List<ClockReminder> =
    text.orEmpty().lines().mapNotNull { line ->
        val at = line.substringBefore('|').toIntOrNull()?.takeIf { it in 0 until 24 * 60 } ?: return@mapNotNull null
        ClockReminder(at, line.substringAfter('|', "").take(60))
    }.sortedBy { it.at }.take(MAX_CLOCK_REMINDERS)

/** The reminders whose time came between two minutes of the day (one each, as the clock passes). */
fun remindersDue(list: List<ClockReminder>, before: Int, now: Int): List<ClockReminder> =
    if (before < 0 || now < 0 || before == now) emptyList() else list.filter { it.at == now }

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
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.x3)) {
        if (askDone) {
            BasicText(t("Done?"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.title, fontWeight = FontWeight.SemiBold))
            BasicText(t("Time's up."), style = TextRole.mutedL)
            FocusButton(t("Take a 5-minute break"), true, onBreak)
            FOCUS_BLOCKS.forEach { minutes -> FocusButton(t("Focus again") + " · $minutes min", false) { onStart(minutes) } }
            FocusButton(t("Finish"), false, onStop)
        } else if (run != null) {
            val left = focusLeft(run, now)
            val fraction = focusFraction(run, now)
            Box(Modifier.size(220.dp).saysOnly(t(if (run.isBreak) "Break" else if (run.pausedLeft != null) "Paused for the call" else "Focus") + ": " + leftWords(left)), contentAlignment = Alignment.Center) {
                Canvas(Modifier.size(220.dp)) {
                    val stroke = Stroke(width = 18.dp.toPx(), cap = StrokeCap.Round)
                    drawArc(Midnight.surface3, -90f, 360f, false, style = stroke)
                    drawArc(if (run.isBreak) Midnight.ok else Midnight.accent, -90f, 360f * fraction, false, style = stroke)
                }
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    BasicText(t(if (run.isBreak) "Break" else if (run.pausedLeft != null) "Paused for the call" else "Focus"), style = TextRole.mutedL)
                    BasicText(leftWords(left.coerceAtLeast(0)), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.display, fontWeight = FontWeight.Bold))
                }
            }
            FocusButton(t("Stop"), false, onStop)
        } else {
            BasicText(t("Pick how long to focus. A ring counts down, then quietly asks if you're done."), style = TextRole.mutedL)
            FOCUS_BLOCKS.forEach { minutes -> FocusButton(t("Focus") + " · $minutes min", minutes == FOCUS_BLOCKS.first()) { onStart(minutes) } }
            SignFollows(signFollows, onSignFollows)
            ClockReminderList()
        }
    }
}

/** What the focus page needs for reminders by the clock: the list, and adding and removing one. */
class ClockReminders(
    val list: List<ClockReminder> = emptyList(),
    val add: (Int, String) -> Unit = { _, _ -> },
    val remove: (Int) -> Unit = {},
)

val LocalClockReminders = compositionLocalOf { ClockReminders() }

/**
 * Reminders by the clock (final design, "Focus, desk sign and reminders"): a time of day
 * and a few words, shown on this phone with a buzz, never as a pop-up on the PC's screen.
 */
@Composable
private fun ClockReminderList() {
    val reminders = LocalClockReminders.current
    var time by remember { mutableStateOf("") }
    var words by remember { mutableStateOf("") }
    val at = parseClock(time)
    Column(Modifier.fillMaxWidth().padding(top = Space.x3), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
        BasicText(t("Reminders by the clock"), style = TextRole.label)
        BasicText(t("Shown on this phone with a buzz, never on the PC's screen."), style = TextRole.muted)
        for (reminder in reminders.list) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                BasicText(clockWords(reminder.at) + " · " + reminder.words.ifBlank { t("Reminder") }, Modifier.weight(1f), style = TextRole.bodyL)
                BasicText(
                    t("Remove"),
                    Modifier.heightIn(min = 48.dp).clickable(role = Role.Button) { reminders.remove(reminder.at) }.padding(Space.x3),
                    style = TextRole.label.copy(color = Midnight.liveText),
                )
            }
        }
        if (reminders.list.size < MAX_CLOCK_REMINDERS) {
            ReminderField(time, t("Time, like 15:30").replace("15:30", clockWords(15 * 60 + 30))) { time = it.take(8) }
            ReminderField(words, t("What to remind you of")) { words = it.take(60) }
            FocusButton(t("Add reminder"), at != null) {
                if (at != null) {
                    reminders.add(at, words)
                    time = ""
                    words = ""
                }
            }
        }
    }
}

@Composable
private fun ReminderField(value: String, hint: String, onChange: (String) -> Unit) {
    BasicTextField(
        value,
        onChange,
        singleLine = true,
        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
            .semantics { contentDescription = hint }
            .background(Midnight.surface1, Shapes.s)
            .border(1.dp, Midnight.line2, Shapes.s)
            .padding(Space.x3),
        textStyle = TextRole.bodyL,
        cursorBrush = SolidColor(Midnight.accent),
        decorationBox = { field ->
            if (value.isEmpty()) BasicText(hint, Modifier.clearAndSetSemantics {}, style = TextRole.muted)
            field()
        },
    )
}

/** The desk sign phone says Focus while a block runs and Free after it: a choice, off at first. */
@Composable
private fun SignFollows(on: Boolean, onChange: (Boolean) -> Unit) =
    SwitchRow("Desk sign follows focus", on, "It says Focus while the timer runs, and Free after.", onChange)

@Composable
private fun FocusButton(words: String, main: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(fontFamily = AppFonts.sans, color = if (main) Midnight.onAccent else Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center),
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(if (main) Midnight.accent else Midnight.surface3, Shapes.m)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(Space.x4),
    )
}
