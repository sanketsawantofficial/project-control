package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class PanicTest {
    private val ack = Json.parseToJsonElement(
        """{"type":"ack","ok":false,"items":[
            {"item":0,"words":"Muted Guest mic","ok":false,"problem":"Guest mic not found in OBS"},
            {"item":1,"words":"Hid Webcam","ok":true},
            {"item":2,"words":"Cut to BRB","ok":true}]}""",
    ).jsonObject

    @Test
    fun theSheetReadsEachLineAsThePcSentIt() {
        val items = readPanicItems(ack)!!
        assertEquals(PanicItem(0, "Muted Guest mic", false, "Guest mic not found in OBS"), items[0])
        assertEquals(PanicItem(2, "Cut to BRB", true), items[2])
        assertEquals(listOf(0), failedItems(items))
    }

    @Test
    fun anOlderPcHasNoSheet() {
        assertNull(readPanicItems(Json.parseToJsonElement("""{"type":"ack","ok":true}""").jsonObject))
    }

    @Test
    fun tryAgainReplacesOnlyItsOwnLines() {
        val sheet = readPanicItems(ack)!!.map { if (it.item == 1) it.copy(back = true) else it }
        val merged = mergePanicItems(sheet, listOf(PanicItem(0, "Muted Guest mic", true)))
        assertEquals(listOf(true, true, true), merged.map { it.ok })
        assertEquals(true, merged[1].back, "what was brought back stays back")
    }

    @Test
    fun theSheetsWordsAreInHindi() {
        for (words in listOf("Hiding…", "Hidden", "Some didn't hide", "Bring back", "Undo all", "Hide the stream now?", "Hide it")) {
            kotlin.test.assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }
}
