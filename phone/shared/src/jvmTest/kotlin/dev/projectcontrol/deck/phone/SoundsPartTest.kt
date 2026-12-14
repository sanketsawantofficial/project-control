package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.ui.BoardSound
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals

/** The sound board on the phone (plan 5.23). */
class SoundsPartTest {
    private val link = FakeLink()
    private val part = SoundsPart(outboxOn(link))

    @Test
    fun theBoardComesInOrderAndASoundWithoutAnIdIsLeftOut() {
        part.heard(
            Json.parseToJsonElement(
                """{"type":"sounds","sounds":[{"id":"a","name":"Airhorn","group":"Fun"},{"name":"No id"},{"id":"b","name":"Drum"}]}""",
            ).jsonObject,
        )
        assertEquals(listOf(BoardSound("a", "Airhorn", "Fun"), BoardSound("b", "Drum", "")), part.sounds)
    }

    @Test
    fun playStopAndTestModeGoToThePc() {
        part.playSound("a")
        part.stopSound()
        part.soundTest(true)
        assertEquals(listOf("sound", "sound_stop", "sound_test"), link.types())
        assertEquals("a", link.sent.first().text("sound"))
    }
}
