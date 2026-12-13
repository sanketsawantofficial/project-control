package dev.projectcontrol.deck.model

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class TapTimesTest {
    private val press = JsonObject(mapOf("type" to JsonPrimitive("press"), "key" to JsonPrimitive("k1")))

    @Test
    fun eachTimeRidesOnTheNextMessageOnce() {
        val times = TapTimes()
        assertEquals(press, times.onto(press), "nothing waits: the message goes as it is")
        times.answered(120)
        times.answered(80)
        val first = times.onto(press)
        assertEquals(JsonPrimitive(120L), first["tapMs"])
        times.sent(first)
        val second = times.onto(press)
        assertEquals(JsonPrimitive(80L), second["tapMs"])
        times.sent(second)
        assertNull(times.onto(press)["tapMs"])
    }

    @Test
    fun aMessageThatDidntGoKeepsItsTime() {
        val times = TapTimes()
        times.answered(95)
        times.onto(press) // the link was down: never sent
        assertEquals(JsonPrimitive(95L), times.onto(press)["tapMs"])
    }

    @Test
    fun onlyTheLatestAreKept() {
        val times = TapTimes(keep = 3)
        (1L..5L).forEach(times::answered)
        assertEquals(3, times.count)
        assertEquals(JsonPrimitive(3L), times.onto(press)["tapMs"])
    }
}
