package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The phone's Stats (final design): the PC's figures, dashes for what OBS hasn't sent, never a guess. */
class StatsTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun liveFiguresReadAsThePcSaysThem() {
        val figures = statsFigures(
            json("""{"liveFor": 300, "dropped": 14, "frames": 223140, "kbps": 6012, "cpu": 3, "fps": 60, "missed": 0, "drawn": 18000}"""),
        )
        assertEquals(listOf("Frames per second", "Bitrate", "Dropped frames", "Missed by OBS"), figures.map { it.label })
        assertEquals("60", figures[0].value)
        assertEquals("6,012 kbps", figures[1].value)
        assertEquals("0.01%", figures[2].value, "as the PC writes 14 of 223,140")
        assertEquals("ok", figures[2].tone)
        assertEquals("0", figures[3].value)
        assertEquals("Drawing keeps up", figures[3].sub)
    }

    @Test
    fun aStruggleShowsAmberAndNothingSentSaysSo() {
        val figures = statsFigures(json("""{"liveFor": 300, "dropped": 300, "frames": 10000, "kbps": 0, "missed": 90, "drawn": 10000}"""))
        assertEquals("3.0%", figures[2].value)
        assertEquals("warn", figures[2].tone)
        assertEquals("Nothing is going out", figures[1].sub)
        assertEquals("warn", figures[3].tone)
    }

    @Test
    fun offAirOrWithNothingFromThePcEveryFigureIsADash() {
        for (numbers in listOf(null, json("{}"), json("""{"cpu": 4}"""))) {
            val figures = statsFigures(numbers)
            assertTrue(figures.all { it.value == "–" || it.label == "Frames per second" }, "$numbers")
            assertEquals("Shows while live", figures[1].sub)
        }
        // Only the vertical stream: its plugin shares no speed
        assertEquals("Shows while live", statsFigures(json("""{"liveFor": 20, "vertical": true}"""))[1].sub)
    }

    @Test
    fun theChartRunsLeftToRightUnderItsTop() {
        assertTrue(bitratePoints(listOf(0L to 6000L)).isEmpty(), "one reading draws nothing")
        val points = bitratePoints(listOf(0L to 6000L, 2L to 3000L, 4L to 6000L))
        assertEquals(0f, points.first().first)
        assertEquals(1f, points.last().first)
        assertTrue(points.all { it.second in 0f..1f })
        assertTrue(points[1].second < points[0].second, "a dip draws lower")
    }

    @Test
    fun lastSeenCountsSecondsThenMinutes() {
        assertEquals("Last seen {n} s ago" to 8, lastSeenWords(8))
        assertEquals("Last seen {n} min ago" to 3, lastSeenWords(200))
        assertEquals("आख़िरी बार {n} सेकंड पहले दिखा", translate("Last seen {n} s ago", Language.Hindi))
    }
}
