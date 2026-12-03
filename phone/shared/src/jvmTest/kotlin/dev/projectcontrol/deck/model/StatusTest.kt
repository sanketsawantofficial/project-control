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
}
