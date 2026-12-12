package dev.projectcontrol.deck.model

import dev.projectcontrol.deck.ui.statusWords
import dev.projectcontrol.deck.ui.Tally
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
        assertEquals("Your PC is connected", statusWords(state("""{"obs":"closed","usesObs":false}""")))
        assertEquals("On air: Gameplay", statusWords(state("""{"obs":"connected","live":true,"scene":"Gameplay"}""")))
        assertEquals("Off air: BRB", statusWords(state("""{"obs":"connected","live":false,"scene":"BRB"}""")))
    }

    @Test
    fun onlyTheVerticalStreamLiveIsOnAir() {
        val vertical = state("""{"obs":"connected","live":false,"liveAny":true,"scene":"BRB","vertical":{"scene":"Vertical main","live":true}}""")
        assertEquals("On air (vertical): Vertical main", statusWords(vertical))
        assertEquals(true, dev.projectcontrol.deck.ui.liveAny(vertical))
        // A PC from before sends only live
        assertEquals(true, dev.projectcontrol.deck.ui.liveAny(state("""{"live":true}""")))
        assertEquals(false, dev.projectcontrol.deck.ui.liveAny(state("""{"live":false}""")))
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
    fun theTallySaysOnlyWhatObsConfirmed() {
        val tally = { s: String? -> dev.projectcontrol.deck.ui.tallyState("Cam", s?.let { state(it) }, linked = true) }
        assertEquals(Tally.OnAir, tally("""{"obs":"connected","live":true,"scene":"Cam"}"""))
        assertEquals(Tally.Recording, tally("""{"obs":"connected","live":false,"recording":true,"scene":"Cam"}"""))
        assertEquals(Tally.Ready, tally("""{"obs":"connected","live":true,"scene":"BRB","preview":"Cam"}"""))
        assertEquals(Tally.OffAir, tally("""{"obs":"connected","live":true,"scene":"BRB"}"""))
        assertEquals(Tally.OffAir, tally("""{"obs":"connected","live":false,"scene":"Cam"}"""))
        assertEquals(Tally.ObsClosed, tally("""{"obs":"closed","live":true,"scene":"Cam"}"""))
        assertEquals(Tally.NoLink, tally(null))
        // No link is never Off air, whatever the last state said
        val last = state("""{"obs":"connected","live":true,"scene":"Cam"}""")
        assertEquals(Tally.NoLink, dev.projectcontrol.deck.ui.tallyState("Cam", last, linked = false))
    }

    @Test
    fun theTallyAndDeskSignWordsAreInHindi() {
        val words = Tally.entries.map { it.words } + dev.projectcontrol.deck.ui.DESK_SIGNS
        for (each in words) {
            kotlin.test.assertNotEquals(each, dev.projectcontrol.deck.ui.translate(each, dev.projectcontrol.deck.ui.Language.Hindi), each)
        }
    }
}
