package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class PreviewTest {
    private fun state(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun previewFirstFollowsWhatObsSays() {
        assertFalse(previewFirstOn(state("""{"obs":"connected","preview":null,"studio":false}""")))
        assertFalse(previewFirstOn(state("""{"obs":"connected"}""")))
        assertFalse(previewFirstOn(null))
        // On before OBS names the Preview scene
        assertTrue(previewFirstOn(state("""{"obs":"connected","preview":null,"studio":true}""")))
        assertEquals("BRB", previewScene(state("""{"preview":"BRB"}""")))
        assertNull(previewScene(state("""{"preview":""}""")))
    }

    @Test
    fun scenesComeInObsOrder() {
        assertEquals(listOf("Starting", "Game", "BRB"), obsScenes(state("""{"scenes":["Starting","Game","BRB"]}""")))
        assertEquals(emptyList(), obsScenes(null))
    }

    @Test
    fun nextSkipsTheSceneOnAirAndGoesRound() {
        val scenes = listOf("Starting", "Game", "BRB")
        kotlin.test.assertEquals("BRB", nextScene(scenes, inPreview = "Starting", onAir = "Game"))
        kotlin.test.assertEquals("Game", nextScene(scenes, inPreview = "BRB", onAir = "Starting"))
        kotlin.test.assertEquals("Starting", nextScene(scenes, inPreview = null, onAir = "Game"))
        kotlin.test.assertNull(nextScene(listOf("Game"), inPreview = "Game", onAir = "Game"))
    }

    @Test
    fun theTransitionIsOnlyWhatObsSays() {
        val state = kotlinx.serialization.json.Json.parseToJsonElement("""{"transition":"Fade","transitions":["Fade","Cut"]}""").jsonObject
        kotlin.test.assertEquals("Fade", obsTransition(state))
        kotlin.test.assertEquals(listOf("Fade", "Cut"), obsTransitions(state))
        kotlin.test.assertNull(obsTransition(null))
    }
}
