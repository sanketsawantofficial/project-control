// Bar keys on the deck (final design, "Phone: bar keys for levels and a timer"): drag up or
// down on a slider key to set its sound's level, with no sheet first. The fill follows the
// finger and snaps to steps of 5, one light tick a step; slide 56 dp to the side for steps
// of 1 (fine control). The PC hears the level up to 30 times a second while you drag, and
// once more when you let go. A tap still opens the sheet with − and +, and the timer key
// lists 5 to 120 minutes with Start.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.BarFeel
import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.JsonObject
import kotlin.math.abs
import kotlin.math.roundToInt

/** Steps of a bar: 5, or 1 once the finger slides this far to the side. */
const val BAR_STEP = 5
const val FINE_SIDEWAYS_DP = 56

/** How often the PC hears the level while you drag: up to 30 times a second. */
const val BAR_SEND_MS = 33L

private val barStart = kotlin.time.TimeSource.Monotonic.markNow()

/** This app's own clock in milliseconds, for spacing a drag's levels. */
fun barNow(): Long = barStart.elapsedNow().inWholeMilliseconds

/** The level after a drag: the start, plus how far up the finger went as a share of the
 *  key's height, snapped to the step and kept between 0 and 100. */
fun barLevelAfter(start: Int, upPx: Float, heightPx: Float, fine: Boolean, feel: BarFeel = BarFeel()): Int {
    val step = if (fine) 1 else feel.step.coerceAtLeast(1)
    // Finger travel (Edit deck): Short reaches the top in 0.6 of the key, Long in 1.6
    val raw = start + upPx / (heightPx * feel.travel).coerceAtLeast(1f) * 100f
    return ((raw / step).roundToInt() * step).coerceIn(0, 100)
}

/** The drag reached or crossed a bar's saved level between two of its levels. */
fun passedSaved(saved: Int?, was: Int?, now: Int): Boolean {
    if (saved == null || was == null) return false
    return now == saved || (was < saved && now > saved) || (was > saved && now < saved)
}

/** What a bar key sends: a sound's level by its "which" ("key:<id>"), and a mute. */
class BarLevels(
    val volume: (String, Int) -> Unit = { _, _ -> },
    val mute: (String, Boolean) -> Unit = { _, _ -> },
)

val LocalBarLevels = staticCompositionLocalOf { BarLevels() }

/** A bar key's level as drawn, and the drag that sets it; level null for any other key. */
class BarDrag(
    val level: Int?,
    val muted: Boolean,
    val modifier: Modifier,
    /** A sound's bar (final design): the speaker button at its foot mutes or unmutes it. */
    val onSpeaker: (() -> Unit)? = null,
    /** A level read as a value: step marks on its side; none for an up and down bar. */
    val marks: Boolean = false,
)

@Composable
fun rememberBarDrag(key: Key, state: JsonObject?, now: () -> Long): BarDrag {
    val level = if (key.kind in SLIDER_KINDS) sliderLevel(key, state) else null
    val levels = LocalBarLevels.current
    val feel = LocalFeel.current
    val fineAt = with(LocalDensity.current) { FINE_SIDEWAYS_DP.dp.toPx() }
    // While the finger is down the bar shows the finger's level, never the PC's
    var dragging by remember(key.id) { mutableStateOf<Int?>(null) }
    if (level == null) return BarDrag(null, false, Modifier)
    val modifier = Modifier
        .pointerInput(key.id, level.which) {
            var start = 0
            var up = 0f
            var startX = 0f
            var sent = -1
            var sentAt = 0L
            detectVerticalDragGestures(
                onDragStart = { at ->
                    start = sliderLevel(key, state)?.volume ?: level.volume
                    up = 0f
                    startX = at.x
                    dragging = start
                },
                onVerticalDrag = { change, dy ->
                    change.consume()
                    up -= dy
                    val next = barLevelAfter(start, up, size.height.toFloat(), abs(change.position.x - startX) > fineAt, key.bar)
                    if (next != dragging) {
                        val was = dragging
                        dragging = next
                        // Passing the saved level (Edit deck): a stronger tick there
                        if (passedSaved(key.bar.saved, was, next)) feel.saved() else feel.touched()
                    }
                    // Send only when I let go (Edit deck): nothing until the finger lifts
                    if (!key.bar.letGo && next != sent && now() - sentAt >= BAR_SEND_MS) {
                        levels.volume(level.which, next)
                        sent = next
                        sentAt = now()
                    }
                },
                onDragEnd = {
                    val last = dragging
                    if (last != null) {
                        levels.volume(level.which, last)
                        // Muted and dragged up: unmuted at the new level
                        if (level.muted && last > start) levels.mute(level.which, false)
                    }
                    dragging = null
                },
                onDragCancel = { dragging = null },
            )
        }
        .drawBehind {
            val share = (dragging ?: level.volume) / 100f
            drawRect(
                color = when {
                    level.muted -> Midnight.text3.copy(alpha = 0.25f)
                    isWarmth(key.kind) -> warmthColour(share).copy(alpha = if (dragging != null) 0.7f else 0.55f)
                    else -> Midnight.accent.copy(alpha = if (dragging != null) 0.45f else 0.3f)
                },
                topLeft = Offset(0f, size.height * (1 - share)),
                size = Size(size.width, size.height * share),
            )
        }
    return BarDrag(
        dragging ?: level.volume, level.muted, modifier,
        onSpeaker = if (level.switch == LevelSwitch.Mute) ({ levels.mute(level.which, !level.muted) }) else null,
        marks = level.switch != LevelSwitch.Steps,
    )
}

/** The lengths a timer key lists, in minutes (the PC takes only these). */
val TIMER_LENGTHS = listOf(5, 10, 15, 20, 30, 45, 60, 90, 120)

/** Sends a timer key's picked length: the key's id and the minutes. */
val LocalTimerPick = staticCompositionLocalOf<(String, Int) -> Unit> { { _, _ -> } }

/** A countdown key that isn't running: a tap lists the lengths first. Running or past 0,
 *  a tap stops it, as before. */
fun timerToPick(key: Key, state: JsonObject?): Boolean {
    if (key.kind != "countdown") return false
    val tone = (((state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject)?.get("tone") as? kotlinx.serialization.json.JsonPrimitive)?.content
    return tone != "on" && tone != "over"
}

/** A stopped timer key's own minutes, from what it says ("3:00" is 3), or null. */
fun timerMinutes(key: Key, state: JsonObject?): Int? {
    val text = (((state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject)?.get("text") as? kotlinx.serialization.json.JsonPrimitive)?.content
    return text?.substringBefore(':')?.trim()?.toIntOrNull()
}

/** The length a timer's list opens on: the key's own minutes, or the nearest listed. */
fun timerStart(minutes: Int?): Int = TIMER_LENGTHS.minByOrNull { abs(it - (minutes ?: 5)) } ?: 5

/** The timer's list (final design): tap a length, then Start. */
@Composable
fun TimerPicker(name: String, opensOn: Int, onStart: (Int) -> Unit, onClose: () -> Unit) {
    var picked by remember { mutableStateOf(opensOn) }
    androidx.compose.ui.window.Popup(
        alignment = androidx.compose.ui.Alignment.Center,
        onDismissRequest = onClose,
        properties = androidx.compose.ui.window.PopupProperties(focusable = true),
    ) {
        androidx.compose.foundation.layout.Column(
            Modifier
                .background(Midnight.surface2, Shapes.m)
                .border(1.dp, Midnight.line2, Shapes.m)
                .padding(Space.x4),
            verticalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(Space.x2),
        ) {
            androidx.compose.foundation.text.BasicText(name, style = TextRole.heading)
            TIMER_LENGTHS.chunked(3).forEach { row ->
                androidx.compose.foundation.layout.Row(horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(Space.x2)) {
                    row.forEach { minutes -> Chip("$minutes min", minutes == picked, ticked = true) { picked = minutes } }
                }
            }
            androidx.compose.foundation.layout.Row(horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(Space.x2)) {
                TourButton(t("Close"), false, onClose)
                TourButton(t("Start"), true) { onStart(picked) }
            }
        }
    }
}

/** A warmth bar's colour: candle-warm at 0, daylight-cool at 1. */
fun warmthColour(share: Float): androidx.compose.ui.graphics.Color {
    val t = share.coerceIn(0f, 1f)
    return androidx.compose.ui.graphics.lerp(Midnight.warmLight, Midnight.coolLight, t)
}
