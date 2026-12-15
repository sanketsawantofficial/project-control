// Festive touches (plan 4.34): a Christmas look from 1 December to 6 January, by the
// phone's own date, the same dates as the PC (pc/core/src/season.rs) and the website;
// tests/apps.test.mjs checks they agree. The PC's Settings › Look › Festive touches turns
// it off here too (the look's "festive"). It only decorates the welcome and pairing
// screens: the deck, Panic, the check before going live and alerts stay plain. Every
// decoration is hidden from TalkBack, and nothing moves with Light effects or with the
// phone's own "remove animations".
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.sin

/** Today's month (1 to 12) and day, by the phone's own clock. */
internal expect fun monthAndDay(): Pair<Int, Int>

object Season {
    /** The first and last day, as (month, day): the window runs over New Year. */
    val FROM = 12 to 1
    val TO = 1 to 6

    /** The PC's switch, as last sent; on until a PC says otherwise. */
    var switchedOn by mutableStateOf(true)

    /** A fixed day for the screen pictures, so they look the same all year. */
    var pinned: Pair<Int, Int>? = null

    fun inWindow(month: Int, day: Int): Boolean {
        val at = month * 100 + day
        return at >= FROM.first * 100 + FROM.second || at <= TO.first * 100 + TO.second
    }

    /** Whether the festive touches show now. */
    val on: Boolean get() = switchedOn && (pinned ?: monthAndDay()).let { (m, d) -> inWindow(m, d) }
}

// Warm gold, soft white and pine: no red bulbs, because red means live and muted
private val gold = Color(0xFFFFC56B)
private val white = Color(0xFFFFF4E0)
private val pine = Color(0xFF4FB286)
private val wire = Color(0xFF3A3A40)
private val hatRed = Color(0xFFD9443F)
private val fur = Color(0xFFF5F5F7)

/** A string of lights across the top, still: a drooping wire with a bulb in each dip. */
@Composable
fun FestiveLights(modifier: Modifier = Modifier) {
    Canvas(modifier.fillMaxWidth().height(22.dp).clearAndSetSemantics { }) {
        val span = 44.dp.toPx()
        val count = (size.width / span).toInt().coerceAtLeast(1)
        val step = size.width / count
        val sag = 8.dp.toPx()
        val top = 2.dp.toPx()
        val path = Path().apply {
            moveTo(0f, top)
            for (i in 0 until count) quadraticTo(step * i + step / 2, top + sag * 2, step * (i + 1), top)
        }
        drawPath(path, wire, style = Stroke(1.5.dp.toPx(), cap = StrokeCap.Round))
        val colours = listOf(gold, white, pine)
        for (i in 0 until count) {
            val x = step * i + step / 2
            val y = top + sag + 3.dp.toPx()
            drawCircle(colours[i % 3].copy(alpha = 0.25f), radius = 6.dp.toPx(), center = Offset(x, y))
            drawCircle(colours[i % 3], radius = 3.dp.toPx(), center = Offset(x, y))
        }
    }
}

/** The mark with a small Santa hat on its top corner while the season is on. */
@Composable
internal fun FestiveMark(size: Dp = 64.dp) {
    Box {
        Mark(size)
        if (Season.on) {
            Canvas(Modifier.size(size * 0.6f).offset(x = size * 0.55f, y = -size * 0.22f).clearAndSetSemantics { }) {
                val u = this.size.width / 24f
                val hat = Path().apply {
                    moveTo(4f * u, 17f * u)
                    cubicTo(5f * u, 10f * u, 9f * u, 5f * u, 14f * u, 4.5f * u)
                    cubicTo(17f * u, 4.2f * u, 19.5f * u, 6.5f * u, 19.5f * u, 11f * u)
                    lineTo(17.5f * u, 11f * u)
                    cubicTo(17f * u, 13f * u, 18f * u, 15f * u, 19f * u, 17f * u)
                    close()
                }
                drawPath(hat, hatRed)
                drawRoundRect(fur, topLeft = Offset(2.5f * u, 16f * u), size = androidx.compose.ui.geometry.Size(18f * u, 4.5f * u), cornerRadius = androidx.compose.ui.geometry.CornerRadius(2.25f * u))
                drawCircle(fur, radius = 2.2f * u, center = Offset(19.5f * u, 11.5f * u))
            }
        }
    }
}

/** A few flakes drifting down behind a screen's words; still with Light effects. */
@Composable
fun Snowfall(modifier: Modifier = Modifier) {
    val moving = LocalEffects.current
    var now by remember { mutableLongStateOf(0L) }
    if (moving) {
        LaunchedEffect(Unit) {
            val start = withFrameMillis { it }
            // Falls for a few seconds, then stops: nothing keeps drawing on a still screen
            while (now < SNOW_MS) withFrameMillis { now = it - start }
        }
    }
    // The last second fades the flakes out; with effects off they stay, still
    val fade = if (moving) ((SNOW_MS - now) / 1000f).coerceIn(0f, 1f) else 1f
    if (fade == 0f) return
    Canvas(modifier.fillMaxSize().clearAndSetSemantics { }) {
        for (i in 0 until FLAKES) {
            // Each flake has its own lane, size and speed, from its number alone
            val lane = (i * 0.618f) % 1f
            val speed = 18f + (i * 7 % 11) * 2f
            val r = (1.2f + (i % 3) * 0.6f).dp.toPx()
            val fall = size.height + 20.dp.toPx()
            val y = ((now / 1000f) * speed.dp.toPx() + i * fall / FLAKES) % fall - 10.dp.toPx()
            val x = lane * size.width + sin((now / 1000f + i).toDouble() * PI / 3).toFloat() * 8.dp.toPx()
            drawCircle(white.copy(alpha = (0.35f + (i % 3) * 0.1f) * fade), radius = r, center = Offset(x, y))
        }
    }
}

private const val FLAKES = 18
private const val SNOW_MS = 6_000L

/** A first-run screen's background: the page colour, then, in the season, snow behind
 *  the words and the lights along the top. */
@Composable
fun FestiveBackdrop(content: @Composable () -> Unit) {
    Box(Modifier.fillMaxSize().background(Midnight.bg)) {
        if (Season.on) {
            Snowfall()
            FestiveLights(Modifier.safeDrawingPadding())
        }
        content()
    }
}

/** The season's greeting, one line, read out like any words. */
const val GREETING = "Merry Christmas"
