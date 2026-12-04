package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class CheckTest {
    private fun state(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    @Test
    fun onlyTheSafeFixesAreCounted() {
        val problems = listOf(
            CheckItem("mic", "Your mic is muted.", "unmute", "Unmute"),
            CheckItem("replay", "The replay buffer is off, so Clip won't save.", "replay", "Start it"),
            CheckItem("scene", "Your break scene, BRB, is on air.", null, null),
            CheckItem("practice", "This is practice mode.", null, null),
        )
        assertEquals(2, safeFixes(problems))
        assertEquals(0, safeFixes(problems.drop(2)))
    }

    @Test
    fun onAirOnlyWhenObsSaysSo() {
        assertTrue(onAir(state("""{"obs":"connected","live":true}"""), vertical = false))
        assertFalse(onAir(state("""{"obs":"connected","live":false}"""), vertical = false))
        assertFalse(onAir(state("""{"obs":"closed"}"""), vertical = false))
        // The vertical canvas has its own
        assertFalse(onAir(state("""{"live":true,"vertical":{"live":false}}"""), vertical = true))
        assertTrue(onAir(state("""{"live":false,"vertical":{"live":true}}"""), vertical = true))
        assertFalse(onAir(state("""{"live":true}"""), vertical = true))
    }

    @Test
    fun theCheckScreensWordsAreInHindi() {
        for (words in listOf("All clear", "Fix the safe ones", "Checks passed", "Count down", "Go live", "Going live in", "Going live…", "Close")) {
            kotlin.test.assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }
}
