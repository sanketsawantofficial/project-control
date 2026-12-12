package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject

class SliderTest {
    private val key = Key("k1", "Music", "", SLIDER_KIND, needsObs = true, hold = false, source = "Desktop Audio")
    private fun state(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun aSliderKeyReadsItsVolumeOnlyAsThePcSaidIt() {
        // OBS hasn't said: no slider, the press answers why
        assertNull(sliderLevel(key, state("""{"obs":"closed"}""")))
        val level = sliderLevel(key, state("""{"keyWords":{"k1":{"text":"Muted","tone":"over","level":40,"muted":true}}}"""))
        // Its "which" names the key, so the PC sets only that key's own sound
        assertEquals(LevelView("key:k1", "Desktop Audio", true, 40), level)
    }
}
