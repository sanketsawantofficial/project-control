// The talk timer (final design, "Phone: talk timer"): a presenter's job for a phone. Time
// left on a ring, slides a minute, Previous, Next and Black screen for PowerPoint or
// Google Slides on the PC, and a buzz at 5 minutes left and at the end. Start slideshow
// starts the show and the timer together; Start timer works without slides.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlin.time.TimeSource

/** The talk lengths to pick from, in minutes. */
val TALK_LENGTHS = listOf(5, 10, 15, 20, 30, 45, 60)

/** The buzz before the end: this many seconds left. */
const val TALK_WARN_SECONDS = 5 * 60L

/** Seconds left of a talk `total` long after `elapsed`; below 0 once it runs over. */
fun talkLeft(total: Long, elapsed: Long): Long = total - elapsed

/** "12:05" left, or "+1:10" over. */
fun talkWords(left: Long): String = if (left >= 0) streamTimeWords(left) else "+" + streamTimeWords(-left)

/** Whether the clock just crossed 5 minutes left or the end, between two looks: the buzz. */
fun talkBuzzes(total: Long, before: Long, after: Long): Boolean {
    val warn = total - TALK_WARN_SECONDS
    val crossed = { at: Long -> before < at && after >= at }
    return (total > TALK_WARN_SECONDS && crossed(warn)) || crossed(total)
}

/** Slides a minute from Next presses since the start, as "1.5"; nothing in the first minute. */
fun slidesRate(nexts: Int, elapsed: Long): String? {
    if (elapsed < 60) return null
    val tenths = kotlin.math.round(nexts * 600.0 / elapsed).toInt()
    return if (tenths % 10 == 0) "${tenths / 10}" else "${tenths / 10}.${tenths % 10}"
}

/** Slide buttons and the buzz, from the Android side. */
class TalkTools(val onPresent: (String) -> Unit, val onBuzz: () -> Unit)

val LocalTalkTools = staticCompositionLocalOf { TalkTools({}, {}) }

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun TalkScreen(onDeck: () -> Unit) {
    val tools = LocalTalkTools.current
    var minutes by remember { mutableIntStateOf(20) }
    var started by remember { mutableStateOf<TimeSource.Monotonic.ValueTimeMark?>(null) }
    var elapsed by remember { mutableLongStateOf(0L) }
    var nexts by remember { mutableIntStateOf(0) }
    val total = minutes * 60L
    LaunchedEffect(started) {
        val from = started ?: return@LaunchedEffect
        while (true) {
            delay(1000)
            val now = from.elapsedNow().inWholeSeconds
            if (talkBuzzes(total, elapsed, now)) tools.onBuzz()
            elapsed = now
        }
    }
    fun start(withSlides: Boolean) {
        if (withSlides) tools.onPresent("start")
        nexts = 0
        elapsed = 0
        started = TimeSource.Monotonic.markNow()
    }
    val big = { size: Int -> TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = size.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center) }
    val left = talkLeft(total, elapsed)
    val leftWords = t(if (left >= 0) "left" else "over")
    val ring: @Composable (Dp) -> Unit = { size ->
        val share = (left.coerceAtLeast(0).toFloat() / total).coerceIn(0f, 1f)
        val colour = when {
            left < 0 -> Midnight.live
            left <= TALK_WARN_SECONDS -> Midnight.warn
            else -> Midnight.accent
        }
        Box(Modifier.size(size).semantics { contentDescription = talkWords(left) + " " + leftWords }, contentAlignment = Alignment.Center) {
            Canvas(Modifier.fillMaxSize()) {
                val stroke = Stroke(width = 14.dp.toPx(), cap = StrokeCap.Round)
                drawArc(Midnight.surface2, 0f, 360f, false, style = stroke)
                drawArc(colour, -90f, 360f * share, false, style = stroke)
            }
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                BasicText(talkWords(left), style = big(0).copy(fontSize = numberSize(if (size < 220.dp) 48 else 56)))
                BasicText(leftWords, style = TextRole.muted)
            }
        }
    }
    WordsAndButtons(
        Modifier.background(Midnight.bg).safeDrawingPadding().padding(Space.x5),
        buttons = { side ->
            if (started == null) {
                JobButton(t("Start slideshow"), Midnight.accent, Midnight.onAccent, { start(true) }, big = true)
                JobButton(t("Start timer"), Midnight.surface2, Midnight.text, { start(false) })
            } else {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    Box(Modifier.weight(1f)) { JobButton(t("Previous"), Midnight.surface2, Midnight.text, { tools.onPresent("previous") }, big = true) }
                    // Beside the ring the two share the width evenly, so Previous stays whole
                    Box(Modifier.weight(if (side) 1f else 2f)) { JobButton(t("Next"), Midnight.accent, Midnight.onAccent, { nexts++; tools.onPresent("next") }, big = true) }
                }
                JobButton(t("Black screen"), Midnight.surface2, Midnight.text, { tools.onPresent("black") })
                if (!side) JobButton(t("Stop timer"), Midnight.surface1, Midnight.text2, { started = null })
            }
            if (!side) BasicText(t("Talk timer job · the PC can change it"), Modifier.fillMaxWidth(), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text3, fontSize = Type.label, textAlign = TextAlign.Center))
            if (side && started != null) {
                // Stop and Deck share a line on its side, so all four rows fit the height
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    Box(Modifier.weight(1f)) { JobButton(t("Stop timer"), Midnight.surface1, Midnight.text2, { started = null }) }
                    Box(Modifier.weight(1f)) { JobButton(t("Deck"), Midnight.surface2, Midnight.text, onDeck) }
                }
            } else JobButton(t("Deck"), Midnight.surface2, Midnight.text, onDeck)
        },
        centred = true,
    ) { side ->
        if (started == null) {
            BasicText(t("Talk timer"), style = big(24))
            BasicText(t("How long is your talk?"), Modifier.padding(top = Space.x2, bottom = Space.x4), style = TextRole.muted)
            // Every length shows: a narrow screen puts them on more lines
            FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.x2, Alignment.CenterHorizontally), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
                TALK_LENGTHS.forEach { each -> Chip("$each min", each == minutes, own = true, ticked = true) { minutes = each } }
            }
        } else {
            ring(if (side) 200.dp else 240.dp)
            slidesRate(nexts, elapsed)?.let { rate ->
                BasicText(rate + " " + t(if (rate == "1") "slide a minute" else "slides a minute"), Modifier.padding(top = Space.x3), style = TextRole.muted)
            }
        }
    }
}
