package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class SoundsTest {
    @Test
    fun testModeShowsOnlyWhenThePcSaysSo() {
        kotlin.test.assertTrue(soundTestOn(Json.parseToJsonElement("""{"soundTest":true}""").jsonObject))
        kotlin.test.assertFalse(soundTestOn(Json.parseToJsonElement("""{"soundTest":false}""").jsonObject))
        kotlin.test.assertFalse(soundTestOn(null))
    }

    @Test
    fun nowPlayingOnlyWhenThePcSaysSo() {
        val state = Json.parseToJsonElement("""{"obs":"connected","nowPlaying":{"id":"s1","name":"Horn"}}""").jsonObject
        assertEquals("s1" to "Horn", nowPlaying(state))
        assertNull(nowPlaying(Json.parseToJsonElement("""{"obs":"connected"}""").jsonObject))
        assertNull(nowPlaying(null))
    }

    @Test
    fun aTappedSoundSaysStartingUntilObsConfirms() {
        assertEquals("Starting…", soundStatus("s1", playingId = null, startingId = "s1"))
        assertEquals("Playing", soundStatus("s1", playingId = "s1", startingId = "s1"))
        assertNull(soundStatus("s2", playingId = "s1", startingId = "s1"))
        for (words in listOf("Now playing", "Playing", "Starting…", "Stop all")) {
            kotlin.test.assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }
}
