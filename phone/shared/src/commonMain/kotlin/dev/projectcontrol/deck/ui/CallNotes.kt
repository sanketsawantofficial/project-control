// The tablet as a meeting console (final design, "Tablet: Meetings"): the call open on the
// PC with its time, one big Mic and camera button, and call notes typed on the tablet,
// marked with the call's time and copied in one tap. With a calendar on the PC, the next
// call shows above it; without one, that card isn't shown.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.coroutines.delay
import kotlin.time.TimeSource

/** The call open on the PC: its program, when it opened, and the PC's clock when it said so. */
data class CallNow(val app: String, val since: Long, val pcNow: Long)

/** The call from the PC's state, or null with no call program open. */
fun callNow(state: JsonObject?): CallNow? {
    val call = state?.get("call") as? JsonObject ?: return null
    val app = (call["app"] as? JsonPrimitive)?.contentOrNull ?: return null
    val since = (call["since"] as? JsonPrimitive)?.longOrNull ?: return null
    val now = (state["now"] as? JsonPrimitive)?.longOrNull ?: since
    return CallNow(app, since, now)
}

/** The next call on the PC's calendar: its title, its start and the PC's clock when it said. */
data class NextCall(val title: String, val at: Long, val pcNow: Long)

/** The next call from the PC's state, or null without a calendar or a call in 12 hours. */
fun nextCall(state: JsonObject?): NextCall? {
    val call = state?.get("nextCall") as? JsonObject ?: return null
    val title = (call["title"] as? JsonPrimitive)?.contentOrNull ?: return null
    val at = (call["at"] as? JsonPrimitive)?.longOrNull ?: return null
    val now = (state["now"] as? JsonPrimitive)?.longOrNull ?: at
    return NextCall(title, at, now)
}

/** How long until it starts: "Starting now", "in 25 min" or "in 2 h 10 min". */
fun untilWords(seconds: Long): String {
    if (seconds < 60) return "Starting now"
    val minutes = (seconds + 59) / 60
    return if (minutes < 60) "in $minutes min" else "in ${minutes / 60} h ${minutes % 60} min"
}

/** The next call card at the top of the tablet's Work panel. */
@Composable
internal fun NextCallCard(state: JsonObject?) {
    val call = nextCall(state) ?: return
    var since by remember(call) { mutableLongStateOf(0L) }
    LaunchedEffect(call) {
        val arrived = TimeSource.Monotonic.markNow()
        while (true) {
            delay(15_000)
            since = arrived.elapsedNow().inWholeSeconds
        }
    }
    val left = call.at - call.pcNow - since
    Column(
        Modifier.fillMaxWidth().padding(top = Space.x2).background(Midnight.surface2, Shapes.l).padding(Space.x3),
        verticalArrangement = Arrangement.spacedBy(Space.x1),
    ) {
        BasicText(t("Next call") + " · " + t(untilWords(left)), style = TextRole.label)
        BasicText(call.title, style = TextRole.bodyL)
    }
}

/** How long the call has gone: the PC's time when it said, moved on by the seconds since. */
fun callSeconds(call: CallNow, secondsSince: Long): Long = (call.pcNow - call.since + secondsSince).coerceAtLeast(0)

/** A mark in the notes: the call's time on a line of its own, ready to type after. */
fun markLine(notes: String, seconds: Long): String {
    val line = streamTimeWords(seconds) + " · "
    return when {
        notes.isEmpty() -> line
        notes.endsWith("\n") -> notes + line
        else -> notes + "\n" + line
    }
}

/** The notes kept for the app's life, Mic and camera, and Copy, from the Android side. */
class CallTools(val notes: MutableState<String>, val onBoth: () -> Unit, val onCopy: (String) -> Unit)

val LocalCallTools = staticCompositionLocalOf { CallTools(mutableStateOf(""), {}, {}) }

/** The call card at the top of the tablet's Work panel, while a call program is open. */
@Composable
internal fun CallCard(state: JsonObject?) {
    val call = callNow(state) ?: return
    val tools = LocalCallTools.current
    // Moved on from when this state came, a tick a second on the tablet's own clock
    var since by remember(call) { mutableLongStateOf(0L) }
    LaunchedEffect(call) {
        val arrived = TimeSource.Monotonic.markNow()
        while (true) {
            delay(1000)
            since = arrived.elapsedNow().inWholeSeconds
        }
    }
    val seconds = callSeconds(call, since)
    Column(
        Modifier.fillMaxWidth().padding(top = Space.x2).background(Midnight.surface2, Shapes.l).padding(Space.x3),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        BasicText(t("This call") + " · " + call.app + " · " + streamTimeWords(seconds), style = TextRole.label)
        BasicText(
            t("Mic and camera"),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center),
            modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp)
                .background(Midnight.surface1, Shapes.l)
                .border(1.dp, Midnight.line2, Shapes.l)
                .clickable(role = Role.Button) { tools.onBoth() }
                .padding(Space.x4),
        )
        BasicText(t("Turns both the other way in the call app"), style = TextRole.muted)
        val notesWords = t("Call notes")
        BasicText(notesWords, modifier = Modifier.padding(top = Space.x2), style = TextRole.label)
        BasicTextField(
            tools.notes.value,
            { tools.notes.value = it.take(4000) },
            modifier = Modifier.fillMaxWidth().heightIn(min = 120.dp, max = 240.dp)
                .semantics { contentDescription = notesWords }
                .background(Midnight.surface1, Shapes.s)
                .border(1.dp, Midnight.line2, Shapes.s)
                .padding(Space.x3),
            textStyle = TextRole.bodyL,
            cursorBrush = SolidColor(Midnight.accent),
            decorationBox = { field ->
                if (tools.notes.value.isEmpty()) BasicText(t("Type here. Mark adds the call's time."), style = TextRole.muted)
                field()
            },
        )
        Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            Chip("Mark", false) { tools.notes.value = markLine(tools.notes.value, seconds) }
            Chip("Copy", false) { tools.onCopy(tools.notes.value) }
            if (tools.notes.value.isNotEmpty()) Chip("Clear", false) { tools.notes.value = "" }
        }
    }
}
