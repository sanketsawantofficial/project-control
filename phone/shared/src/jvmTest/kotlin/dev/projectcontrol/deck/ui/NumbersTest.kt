package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class NumbersTest {
    private fun numbers(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun dashesUntilObsSendsANumber() {
        for (kind in listOf("number.live", "number.dropped", "number.speed", "number.cpu", "number.clips")) {
            assertEquals(NO_NUMBER, numberWords(kind, null))
            assertEquals(NO_NUMBER, numberWords(kind, numbers("{}")))
        }
        // One look has time and frames but no speed yet
        assertEquals(NO_NUMBER, numberWords("number.speed", numbers("""{"liveFor":5,"dropped":0,"frames":150}""")))
    }

    @Test
    fun eachNumberInPlainWords() {
        val live = numbers("""{"liveFor":3725,"dropped":12,"frames":3000,"kbps":6000}""")
        assertEquals("1:02:05", numberWords("number.live", live))
        assertEquals("12 (0.4%)", numberWords("number.dropped", live))
        assertEquals("6000 kbps", numberWords("number.speed", live))
        assertEquals("0", numberWords("number.dropped", numbers("""{"dropped":0,"frames":0}""")))
    }

    @Test
    fun onlyPagesWithANumberKeyAskForNumbers() {
        fun key(kind: String) = Key(id = kind, label = kind, icon = "", kind = kind, needsObs = true, hold = false)
        assertTrue(wantsNumbers(listOf(key("scene"), key("number.live"))))
        assertFalse(wantsNumbers(listOf(key("scene"), key("mute.toggle"))))
    }

    @Test
    fun processorUseAndClipsShowOnlyWhatThePcSent() {
        val live = numbers("""{"liveFor":5,"cpu":12,"clips":1}""")
        assertEquals("12%", numberWords("number.cpu", live))
        assertEquals("1 clip", numberWords("number.clips", live))
        assertEquals("3 clips", numberWords("number.clips", numbers("""{"clips":3}""")))
        assertEquals(NO_NUMBER, numberWords("number.cpu", numbers("""{"liveFor":5}""")))
    }

    @Test
    fun howBusyThePcIsShowsOffAirToo() {
        val off = numbers("""{"pcProcessor":37,"pcMemory":62}""")
        assertEquals("37%", numberWords("number.pc.processor", off))
        assertEquals("62%", numberWords("number.pc.memory", off))
        // Windows doesn't say how busy this graphics card is
        assertEquals(NO_NUMBER, numberWords("number.pc.graphics", off))
        assertEquals(NO_NUMBER, numberWords("number.cpu", off))
        assertEquals("8%", numberWords("number.pc.graphics", numbers("""{"pcGraphics":8}""")))
    }

    @Test
    fun theVerticalStreamAloneShowsItsTimeAndSaysWhatItsPluginDoesntShare() {
        val vertical = numbers("""{"liveFor":65,"vertical":true,"cpu":9}""")
        assertEquals("0:01:05", numberWords("number.live", vertical))
        assertEquals(NOT_SHARED, numberWords("number.speed", vertical))
        assertEquals(NOT_SHARED, numberWords("number.dropped", vertical))
        assertEquals("9%", numberWords("number.cpu", vertical))
    }
}
