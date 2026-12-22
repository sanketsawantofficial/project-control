package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class TimerBarTest {
    private fun state(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    @Test
    fun aRunningCountdownSendsItsTimeLeftForTheBar() {
        // Final design, "Bar keys: every state": running and ended timers drawn as a bar
        val timer = Key("k1", "Timer", "", "countdown", needsObs = false, hold = false)
        assertEquals(40, timeLeft(timer, state("""{"keyWords":{"k1":{"text":"2:00","tone":"on","timeLeft":40}}}""")))
        assertEquals(0, timeLeft(timer, state("""{"keyWords":{"k1":{"text":"Over 0:10","tone":"over","timeLeft":0}}}""")))
        assertNull(timeLeft(timer, state("""{"keyWords":{"k1":{"text":"5:00","tone":"neutral"}}}""")))
    }
}
