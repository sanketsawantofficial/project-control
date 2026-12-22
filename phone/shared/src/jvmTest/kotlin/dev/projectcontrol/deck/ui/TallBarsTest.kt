package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.BarFeel
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** A bar key's options from the PC's Edit deck (final design, "Edit deck: a bar key"). */
class TallBarsTest {
    private fun key(id: String, kind: String = "scene", bar: BarFeel = BarFeel()) =
        Key(id, id, "", kind, needsObs = false, hold = false, bar = bar)

    @Test
    fun theDeckMessageCarriesHowABarFeels() {
        val message = Json.parseToJsonElement(
            """{"type":"deck","id":"d1","profile":"Mix","pages":[{"id":"p","name":"Mix","keys":[
               {"id":"mic","label":"Mic","icon":"","kind":"volume.slider","bar":{"step":10,"travel":"long","saved":70,"letGo":true,"tall":3,"tap":"mute"}},
               {"id":"odd","label":"Odd","icon":"","kind":"volume.slider","bar":{"step":7,"tall":9,"saved":300}},
               {"id":"plain","label":"Plain","icon":"","kind":"volume.slider"}]}]}""",
        ) as JsonObject
        val keys = readDeck(message)!!.pages.single().keys
        assertEquals(BarFeel(step = 10, travel = 1.6f, saved = 70, letGo = true, tall = 3, tapMutes = true), keys[0].bar)
        // Values the PC never sends fall back to the usual feel
        assertEquals(BarFeel(tall = 3), keys[1].bar)
        assertEquals(BarFeel(), keys[2].bar)
    }

    @Test
    fun stepsAndFingerTravelChangeWhereADragLands() {
        // Steps of 10: a little up snaps to the nearest 10
        assertEquals(50, barLevelAfter(40, upPx = 14f, heightPx = 200f, fine = false, BarFeel(step = 10)))
        // Long travel: half the key's height goes less far than with Normal
        assertEquals(70, barLevelAfter(40, upPx = 100f, heightPx = 200f, fine = false, BarFeel(travel = 1.6f)))
        assertEquals(90, barLevelAfter(40, upPx = 100f, heightPx = 200f, fine = false, BarFeel()))
        // Short travel reaches the top sooner
        assertEquals(100, barLevelAfter(40, upPx = 100f, heightPx = 200f, fine = false, BarFeel(travel = 0.6f)))
        // Fine control is still steps of 1
        assertEquals(44, barLevelAfter(40, upPx = 7f, heightPx = 200f, fine = true, BarFeel(step = 10)))
    }

    @Test
    fun theSavedLevelTicksWhenReachedOrCrossed() {
        assertTrue(passedSaved(70, 65, 70))
        assertTrue(passedSaved(70, 65, 75))
        assertTrue(passedSaved(70, 80, 60))
        assertFalse(passedSaved(70, 50, 55))
        assertFalse(passedSaved(null, 65, 75))
        assertFalse(passedSaved(70, null, 70))
    }

    @Test
    fun aTallBarTakesThePlacesUnderItAndTheRestFillIn() {
        val keys = listOf(
            key("a"),
            key("mic", "volume.slider", BarFeel(tall = 3)),
            key("b"), key("c"), key("d"), key("e"),
        )
        assertTrue(hasTallBars(keys))
        val placed = packKeys(keys, across = 3).associate { it.key.id to Triple(it.column, it.row, it.tall) }
        assertEquals(Triple(0, 0, 1), placed["a"])
        assertEquals(Triple(1, 0, 3), placed["mic"])
        assertEquals(Triple(2, 0, 1), placed["b"])
        assertEquals(Triple(0, 1, 1), placed["c"])
        assertEquals(Triple(2, 1, 1), placed["d"])
        assertEquals(Triple(0, 2, 1), placed["e"])
        assertEquals(3, packedRows(packKeys(keys, 3)))
    }

    @Test
    fun onlyBarKeysStandTall() {
        val notABar = key("scene", "scene", BarFeel(tall = 3))
        assertEquals(1, tallOf(notABar))
        assertFalse(hasTallBars(listOf(notABar, key("x"))))
    }
}
