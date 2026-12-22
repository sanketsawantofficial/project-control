package dev.projectcontrol.deck.model

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals

/** The tablet's own order (final design, "Edit keys for every device"). */
class TabletOrderTest {
    private fun key(id: String) = Key(id, id, "", "scene", needsObs = false, hold = false)

    @Test
    fun aTabletTakesItsOwnOrderAndAPhoneKeepsTheDecks() {
        val keys = listOf(key("a"), key("b"), key("c"), key("d"))
        val order = listOf("c", "a")
        assertEquals(listOf("c", "a", "b", "d"), keysFor(keys, "tablet", order).map { it.id })
        assertEquals(listOf("a", "b", "c", "d"), keysFor(keys, "phone", order).map { it.id })
        assertEquals(listOf("a", "b", "c", "d"), keysFor(keys, "tablet", emptyList()).map { it.id })
    }

    @Test
    fun theDeckMessageCarriesTheTabletsOrder() {
        val message = Json.parseToJsonElement(
            """{"type":"deck","id":"d","profile":"P","profiles":["P"],"pages":[],"bar":[],"tabletOrder":["k2","k1"]}""",
        ) as JsonObject
        assertEquals(listOf("k2", "k1"), readDeck(message)!!.tabletOrder)
    }
}
