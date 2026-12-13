package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.model.readDeck
import dev.projectcontrol.deck.ui.NOTE_FOR
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** The deck's state on the phone (plan 5.23): taps, notes and Mic Guard's warnings. */
class DeckPartTest {
    private val pace = FakePace()
    private val link = FakeLink()
    private val outbox = outboxOn(link)
    private var buzzes = 0
    private val part = DeckPart(outbox, pace) { buzzes++ }

    private fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    @Test
    fun aNoteShowsForAMomentThenGoes() {
        part.note("Hidden. Tap Undo to bring it back.")
        assertEquals("Hidden. Tap Undo to bring it back.", part.toast)
        pace.advance(NOTE_FOR + 1)
        assertNull(part.toast)
    }

    @Test
    fun aTapSendsTheKeyOfTheDeckOnScreen() {
        val deck = readDeck(json("""{"type":"deck","id":"main","name":"Main","pages":[{"name":"One","keys":[{"id":"k1","label":"Mic","kind":"obs.mute"}]}]}"""))
        part.deck = deck
        val key = deck!!.pages.first().keys.first()
        part.press(key)
        assertEquals("press", link.last().text("type"))
        assertEquals("main", link.last().text("deck"))
        assertEquals("k1", link.last().text("key"))
    }

    @Test
    fun aTapThatWorkedShowsOnTheKeyNotInANote() {
        part.showAnswer(Outbox.Ack(safety = false, tap = true, worked = true, said = "Done"))
        assertNull(part.toast)
        part.showAnswer(Outbox.Ack(safety = true, tap = false, worked = true, said = "Hidden"))
        assertEquals("Hidden", part.toast)
        // Panic's answer never waits while live
        assertNull(part.holdableToast)
        part.showAnswer(Outbox.Ack(safety = false, tap = false, worked = true, said = "Clip saved"))
        assertEquals("Clip saved", part.holdableToast)
    }

    @Test
    fun micGuardBuzzesOnceAndClears() {
        part.heardAlert(json("""{"type":"alert","kind":"mic_guard","text":"You're muted","app":"Zoom"}"""))
        part.heardAlert(json("""{"type":"alert","kind":"mic_guard","text":"You're muted","app":"Zoom"}"""))
        assertEquals(1, buzzes)
        assertEquals("Zoom", part.guardApp)
        part.heardVoice(json("""{"type":"voice","db":"-20.5"}"""))
        assertEquals(-20.5f, part.voiceDb)
        part.heardAlertClear(json("""{"type":"alert_clear","kind":"mic_guard"}"""))
        assertEquals(emptyMap(), part.alerts)
        assertNull(part.voiceDb)
    }

    @Test
    fun micGuardsAnswersAndLevelsGoToThePc() {
        part.guardPause()
        assertEquals("pause", link.last().text("answer"))
        part.volume("key:k2", 40)
        assertEquals("k2", link.last().text("key"))
        assertEquals("40", link.last().text("volume"))
    }
}
