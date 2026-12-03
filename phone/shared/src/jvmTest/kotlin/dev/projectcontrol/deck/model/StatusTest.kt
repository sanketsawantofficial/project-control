package dev.projectcontrol.deck.model

import dev.projectcontrol.deck.ui.statusWords
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject

class StatusTest {
    private fun state(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun theTopLineSaysWhatOBSConfirmed() {
        assertEquals("OBS is closed", statusWords(null))
        assertEquals("OBS is closed", statusWords(state("""{"obs":"closed","live":true}""")))
        assertEquals("On air: Gameplay", statusWords(state("""{"obs":"connected","live":true,"scene":"Gameplay"}""")))
        assertEquals("Off air: BRB", statusWords(state("""{"obs":"connected","live":false,"scene":"BRB"}""")))
    }

    @Test
    fun levelsAreReadAsOBSConfirmedThem() {
        val levels = dev.projectcontrol.deck.ui.levelsOf(
            state("""{"levels":[{"which":"mic","name":"Mic/Aux","muted":true,"volume":80},{"which":"desktop","name":"Desktop Audio","muted":false,"volume":55}]}"""),
        )
        assertEquals(2, levels.size)
        assertEquals(dev.projectcontrol.deck.ui.LevelView("mic", "Mic/Aux", true, 80), levels[0])
        assertEquals(55, levels[1].volume)
        assertEquals(emptyList(), dev.projectcontrol.deck.ui.levelsOf(null))
    }

    @Test
    fun theTallyLightsOnlyWhenOBSSaysItsSceneIsLive() {
        val tally = { scene: String, s: kotlinx.serialization.json.JsonObject? -> dev.projectcontrol.deck.ui.tallyOn(scene, s) }
        assertEquals(true, tally("Cam", state("""{"obs":"connected","live":true,"scene":"Cam"}""")))
        assertEquals(false, tally("Cam", state("""{"obs":"connected","live":false,"scene":"Cam"}""")))
        assertEquals(false, tally("Cam", state("""{"obs":"connected","live":true,"scene":"BRB"}""")))
        assertEquals(false, tally("Cam", state("""{"obs":"closed","live":true,"scene":"Cam"}""")))
        assertEquals(false, tally("Cam", null))
    }
}
