// The phone's Stats (final design, "Phone: Stats screen"): the stream's health at arm's
// length, without opening the PC. The same figures the PC's Stats shows, from OBS, asked
// for every 2 seconds only while this screen is open. Nothing is guessed: a figure OBS
// hasn't sent is a dash, and figures that stop coming grey out with how long ago they
// were last seen, never a frozen number that looks live.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.longOrNull

/** One figure: its name, the number, what the number means, and whether it needs a look. */
data class StatFigure(val label: String, val value: String, val sub: String, val tone: String)

/** Figures that stop coming for this long are shown as last seen, greyed. */
const val STATS_STALE_SECONDS = 6

/** The chart keeps this many minutes of the bitrate. */
const val STATS_CHART_MINUTES = 10

/** "6,012" for 6012. */
private fun thousands(number: Long): String =
    number.toString().reversed().chunked(3).joinToString(",").reversed()

/** "0.02%", "1.5%", "0%" of a share of a whole, as the PC writes it. */
private fun percent(part: Long, whole: Long): String {
    if (whole <= 0 || part <= 0) return "0%"
    val value = part * 100.0 / whole
    return if (value < 0.1) {
        val hundredths = kotlin.math.round(value * 100).toLong()
        "0.${hundredths.toString().padStart(2, '0')}%"
    } else {
        val tenths = kotlin.math.round(value * 10).toLong()
        "${tenths / 10}.${tenths % 10}%"
    }
}

/**
 * The four big figures from the PC's numbers, in the PC's words: frames a second, the
 * bitrate, dropped frames and frames missed by OBS. Off air, or with nothing from OBS,
 * each is a dash that says why.
 */
fun statsFigures(numbers: JsonObject?): List<StatFigure> {
    fun number(name: String) = (numbers?.get(name) as? JsonPrimitive)?.longOrNull
    val live = number("liveFor") != null && numbers?.get("vertical") == null
    val fps = number("fps")
    val kbps = number("kbps")
    val dropped = number("dropped")
    val frames = number("frames")
    val missed = number("missed")
    val drawn = number("drawn")
    return listOf(
        if (fps != null) StatFigure("Frames per second", "$fps", "As OBS draws them", "ok")
        else StatFigure("Frames per second", "–", "OBS hasn't said", "none"),
        when {
            kbps != null -> StatFigure("Bitrate", "${thousands(kbps)} kbps", if (kbps == 0L) "Nothing is going out" else "Sending", if (kbps == 0L) "warn" else "ok")
            live -> StatFigure("Bitrate", "–", "Shows after 2 seconds", "none")
            else -> StatFigure("Bitrate", "–", "Shows while live", "none")
        },
        if (dropped != null && frames != null) {
            val bad = frames > 0 && dropped * 100 >= frames // 1% or more
            StatFigure("Dropped frames", percent(dropped, frames), if (bad) "Lost on the network" else "The network keeps up", if (bad) "warn" else "ok")
        } else {
            StatFigure("Dropped frames", "–", "Shows while live", "none")
        },
        if (missed != null && drawn != null) {
            val bad = drawn > 0 && missed * 200 >= drawn // 0.5% or more
            StatFigure("Missed by OBS", thousands(missed), if (bad) "OBS is overloaded" else "Drawing keeps up", if (bad) "warn" else "ok")
        } else {
            StatFigure("Missed by OBS", "–", "OBS hasn't said", "none")
        },
    )
}

/**
 * The bitrate chart's points, oldest at the left, each 0 to 1 across and 0 (the foot) to
 * 1 (a little above the fastest reading) up. Empty until there are two readings.
 */
fun bitratePoints(readings: List<Pair<Long, Long>>): List<Pair<Float, Float>> {
    if (readings.size < 2) return emptyList()
    val first = readings.first().first
    val span = (readings.last().first - first).coerceAtLeast(1).toFloat()
    val top = (readings.maxOf { it.second } * 1.08f).coerceAtLeast(1f)
    return readings.map { (at, kbps) -> (at - first) / span to (kbps / top).coerceIn(0f, 1f) }
}

/** "Last seen {n} s ago" or "Last seen {n} min ago", and the number for {n}. */
fun lastSeenWords(seconds: Int): Pair<String, Int> =
    if (seconds < 60) "Last seen {n} s ago" to seconds else "Last seen {n} min ago" to seconds / 60

@Composable
fun StatsPage(numbers: JsonObject?, modifier: Modifier) {
    // The bitrate since this screen opened, and the figures last seen, kept while it's open
    val readings = remember { mutableStateListOf<Pair<Long, Long>>() }
    var lastSeen by remember { mutableStateOf<JsonObject?>(null) }
    var ticks by remember { mutableStateOf(0L) } // seconds since this screen opened
    var seenAt by remember { mutableStateOf(0L) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(1000)
            ticks += 1
        }
    }
    LaunchedEffect(numbers) {
        val got = numbers ?: return@LaunchedEffect
        lastSeen = got
        seenAt = ticks
        val kbps = (got["kbps"] as? JsonPrimitive)?.longOrNull
        if (kbps != null) {
            readings += ticks to kbps
            while (readings.size > 2 && readings.first().first < ticks - STATS_CHART_MINUTES * 60) readings.removeAt(0)
        }
    }
    val live = (lastSeen?.get("liveFor") as? JsonPrimitive)?.longOrNull != null
    val since = (ticks - seenAt).toInt()
    // Live figures that stopped: greyed, with how long ago; off air nothing goes stale
    val stale = live && since > STATS_STALE_SECONDS
    Column(modifier.verticalScroll(rememberScrollState()).testTag("stats-page"), verticalArrangement = Arrangement.spacedBy(Space.x3)) {
        BasicText(t("Stats"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.title, fontWeight = FontWeight.SemiBold))
        BasicText(
            when {
                stale -> lastSeenWords(since).let { (words, n) -> t("Not connected to the PC.") + " " + t(words).replace("{n}", "$n") }
                lastSeen == null -> t("Waiting for the PC's figures.")
                live -> t("From OBS, through the PC, every 2 seconds.")
                else -> t("Off air: the bitrate and dropped frames show once you go live.")
            },
            style = TextRole.muted,
        )
        val figures = statsFigures(lastSeen)
        Column(Modifier.alpha(if (stale) 0.45f else 1f), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            for (pair in figures.chunked(2)) {
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    for (figure in pair) FigureCard(figure, stale, Modifier.weight(1f))
                }
            }
        }
        // The bitrate since this screen opened
        val points = bitratePoints(readings)
        Column(
            Modifier.fillMaxWidth().alpha(if (stale) 0.45f else 1f).background(Midnight.surface2, Shapes.m).padding(Space.x4),
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            BasicText(t("Bitrate since you opened this"), style = TextRole.label)
            if (points.isEmpty()) {
                BasicText(t(if (live) "The chart fills in over the next few seconds." else "The chart starts when you go live."), style = TextRole.muted)
            } else {
                val lineColour = Midnight.text
                Canvas(Modifier.fillMaxWidth().height(120.dp).semantics { contentDescription = "Bitrate chart" }) {
                    val path = Path()
                    points.forEachIndexed { index, (x, y) ->
                        val at = Offset(x * size.width, size.height - y * (size.height - 6f))
                        if (index == 0) path.moveTo(at.x, at.y) else path.lineTo(at.x, at.y)
                    }
                    drawPath(path, lineColour, style = Stroke(width = 2.dp.toPx(), join = StrokeJoin.Round))
                }
            }
        }
        BasicText(t("While you edit, the PC's Stats shows editing figures. Open it on the PC for those."), style = TextRole.muted)
    }
}

/** One big figure: the name, the number, and its dot beside what it means. */
@Composable
private fun FigureCard(figure: StatFigure, stale: Boolean, modifier: Modifier) {
    val said = t(figure.label) + ": " + figure.value + ", " + t(figure.sub)
    Column(
        modifier.background(Midnight.surface2, Shapes.m).padding(Space.x4).semantics { contentDescription = said },
        verticalArrangement = Arrangement.spacedBy(Space.x1),
    ) {
        BasicText(t(figure.label), style = TextRole.label)
        BasicText(figure.value, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.title, fontWeight = FontWeight.Medium))
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x1)) {
            val dot = when {
                stale || figure.tone == "none" -> Midnight.text3
                figure.tone == "warn" -> Midnight.warn
                else -> Midnight.ok
            }
            Box(Modifier.size(6.dp).background(dot, CircleShape))
            BasicText(t(figure.sub), style = TextRole.muted)
        }
    }
}
