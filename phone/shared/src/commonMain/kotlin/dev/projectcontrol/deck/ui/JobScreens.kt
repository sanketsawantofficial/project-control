// Two jobs the PC can give a phone (module 67): Clock, the stream's time and the show
// plan's timer in big numbers; and Helper, only Mic Guard's warnings and Panic, so there is
// nothing else to press by mistake. Both show only what OBS confirmed.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import kotlin.time.TimeSource

/** "1:02:05" or "12:05": how long the stream has been live. */
fun streamTimeWords(seconds: Long): String {
    val s = seconds.coerceAtLeast(0)
    val (h, m, sec) = Triple(s / 3600, s % 3600 / 60, s % 60)
    val tail = "${sec.toString().padStart(2, '0')}"
    return if (h > 0) "$h:${m.toString().padStart(2, '0')}:$tail" else "$m:$tail"
}

/** OBS's live time from its stream status, moved on by the time since it arrived; null
 *  off air or before OBS said. */
fun liveSeconds(numbers: JsonObject?, live: Boolean, sinceArrivedMs: Long): Long? {
    if (!live) return null
    val liveFor = (numbers?.get("liveFor") as? JsonPrimitive)?.longOrNull ?: return null
    return liveFor + sinceArrivedMs / 1000
}

/** The jobs that take the whole screen: "clock", "helper" or "talk". */
val JOB_SCREENS = listOf("clock", "helper", "talk")

@Composable
fun ClockScreen(
    state: JsonObject?,
    numbers: JsonObject?,
    onWantNumbers: (Boolean) -> Unit,
    planPart: String?,
    planLeft: String?,
    onBreak: Boolean,
    onDeck: () -> Unit,
) {
    LaunchedEffect(Unit) { onWantNumbers(true) }
    val live = state != null && (onAir(state, false) || onAir(state, true))
    // A tick a second; the time since OBS's last figure arrived
    var arrived by remember { mutableStateOf(TimeSource.Monotonic.markNow()) }
    var tick by remember { mutableLongStateOf(0L) }
    LaunchedEffect(numbers) { arrived = TimeSource.Monotonic.markNow() }
    LaunchedEffect(Unit) {
        while (true) {
            kotlinx.coroutines.delay(1000)
            tick++
        }
    }
    @Suppress("UNUSED_EXPRESSION") tick
    val seconds = liveSeconds(numbers, live, arrived.elapsedNow().inWholeMilliseconds)
    val obs = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
    val title = when {
        state == null -> "NO LINK"
        !obs -> "OBS is closed"
        onBreak -> "On a break"
        live -> "On air"
        else -> "Off air"
    }
    // The part's time left large, then which part it is
    val part: @Composable () -> Unit = {
        if (planPart != null && planLeft != null) {
            val over = planLeft.startsWith("Over by")
            BasicText(
                if (over) t("Over by") + planLeft.removePrefix("Over by") else planLeft,
                style = TextStyle(fontFamily = AppFonts.sans,
                    color = if (over) Midnight.liveText else Midnight.text,
                    fontSize = numberSize(48), fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center,
                ),
            )
            BasicText(t("Left in") + " " + planPart, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL, textAlign = TextAlign.Center))
        }
    }
    val job: @Composable () -> Unit = {
        BasicText(t("Clock job · the PC can change it"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text3, fontSize = Type.label, textAlign = TextAlign.Center), modifier = Modifier.fillMaxWidth())
    }
    WordsAndButtons(
        Modifier.background(Midnight.bg).safeDrawingPadding().padding(Space.x6),
        buttons = { side ->
            if (side) Column(Modifier.fillMaxWidth().padding(bottom = Space.x5), horizontalAlignment = Alignment.CenterHorizontally) { part() }
            job()
            JobButton(t("Deck"), Midnight.surface2, Midnight.text, onDeck)
        },
        centred = true,
    ) { side ->
        BasicText(
            t(title),
            style = TextStyle(fontFamily = AppFonts.sans, color = if (live && !onBreak) Midnight.liveText else Midnight.text2, fontSize = Type.titleS, fontWeight = FontWeight.SemiBold),
        )
        Spacer(Modifier.size(8.dp))
        BasicText(
            seconds?.let(::streamTimeWords) ?: "–:––",
            // "1:02:05" fits a 360 dp phone upright, and half a 640 dp one on its side
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = numberSize(if (side) 76 else 80), fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center),
        )
        // The final design's clock (board "Phone jobs"): where the time comes from, under it
        BasicText(t("Live time, from OBS"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL))
        if (!side && planPart != null && planLeft != null) {
            Spacer(Modifier.size(40.dp))
            part()
        }
    }
}

@Composable
fun HelperScreen(
    state: JsonObject?,
    alerts: Map<String, String>,
    canUndo: Boolean,
    onMeantIt: () -> Unit,
    onUnmute: () -> Unit,
    onPause: () -> Unit,
    onMicSettings: () -> Unit,
    onPanic: () -> Unit,
    onUndo: () -> Unit,
    onDeck: () -> Unit,
) {
    // Panic keeps its place whichever way the phone is turned: only the warnings scroll
    WordsAndButtons(
        Modifier.background(Midnight.bg).safeDrawingPadding().padding(Space.x5),
        buttons = { side ->
            val why: @Composable () -> Unit = {
                BasicText(
                    t("Only warnings and Panic, so nothing else can be pressed by mistake."),
                    modifier = Modifier.fillMaxWidth(),
                    style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.label, textAlign = TextAlign.Center),
                )
            }
            val undo: @Composable () -> Unit = { if (canUndo) JobButton(t("Undo Panic"), Midnight.surface3, Midnight.text, onUndo) }
            // On its side Panic is on top, in sight even at the largest text size
            if (!side) { why(); undo() }
            JobButton(t("Panic"), Midnight.panic, Color.White, onPanic, big = true)
            if (side) undo()
            JobButton(t("Deck"), Midnight.surface2, Midnight.text, onDeck)
            if (side) why()
        },
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(Space.x3)) {
            val obs = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
            val live = state != null && (onAir(state, false) || onAir(state, true))
            androidx.compose.foundation.layout.Row(
                Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BasicText(t("Helper"), style = TextRole.headingS, modifier = Modifier.weight(1f))
                if (live) BasicText("● " + t("On air"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.body, fontWeight = FontWeight.Medium))
            }
            val micName = (state?.get("micName") as? JsonPrimitive)?.contentOrNull
            val muted = (state?.get("mic") as? JsonPrimitive)?.contentOrNull == "muted"
            if (alerts.isEmpty()) {
                val words = when {
                    state == null -> "Not connected"
                    !obs -> "OBS is closed"
                    micName.isNullOrEmpty() -> "No mic found in OBS"
                    muted -> "Mic muted"
                    else -> "Mic on. Mic Guard is watching."
                }
                BasicText(t(words), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.titleS))
            }
            for ((_, words) in streamAlerts(alerts)) HealthBanner(words, onHide = null)
            for ((kind, words) in guardAlerts(alerts)) {
                AlertBanner(
                    words,
                    onMeantIt = if (kind == "mic_guard") onMeantIt else null,
                    onUnmute = if (kind == "mic_guard") onUnmute else null,
                    onPause = onPause,
                    onMicSettings = if (kind == "silent_mic") onMicSettings else null,
                )
            }
        }
    }
}

@Composable
internal fun JobButton(words: String, back: Color, front: Color, onClick: () -> Unit, big: Boolean = false) {
    BasicText(
        words,
        style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = if (big) Type.titleS else Type.bodyL, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center),
        // Panic is 64 tall and the other buttons 56, with 16 corners (final design)
        modifier = Modifier.fillMaxWidth().heightIn(min = if (big) Final.panic else Final.buttonMain)
            .background(back, androidx.compose.foundation.shape.RoundedCornerShape(Final.radiusButton))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(vertical = if (big) 18.dp else 16.dp),
    )
}

/** Identify: the phone's name, big, for 3 s, so you know which phone the PC means. */
@Composable
fun IdentifyScreen(name: String, onDone: () -> Unit) {
    LaunchedEffect(name) {
        kotlinx.coroutines.delay(IDENTIFY_MS)
        onDone()
    }
    // The final design's Identify (board "Phone jobs"): the page stays black, the name large
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).clickable(onClick = onDone).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(t("The PC is pointing at"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL))
        Spacer(Modifier.size(Space.x2))
        BasicText(name, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = 48.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center))
        Spacer(Modifier.size(Space.x2))
        BasicText(t("Goes away in 3 seconds"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL))
    }
}

const val IDENTIFY_MS = 3000L
