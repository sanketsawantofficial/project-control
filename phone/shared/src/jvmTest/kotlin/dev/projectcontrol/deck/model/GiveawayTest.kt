package dev.projectcontrol.deck.model

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

class GiveawayTest {
    private fun state(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun anOpenGiveawayShowsItsCountAndWinnerButNoNames() {
        val g = giveawayOf(
            state(
                """{"type":"state","giveaway":{"open":true,"taking":true,"keyword":"!join","count":23,""" +
                    """"left":60,"winner":{"name":"ana","platform":"kick"},"canDraw":true}}""",
            ),
        )!!
        assertEquals("Giveaway: 23 entries. Type !join to enter.", giveawayLine(g))
        assertEquals("Winner: ana (Kick)", giveawayWinner(g))
        assertTrue(g.canDraw)
    }

    @Test
    fun noGiveawayOrAnEndedOneShowsNothing() {
        assertNull(giveawayOf(null))
        assertNull(giveawayOf(state("""{"type":"state"}""")), "an older PC")
        assertNull(giveawayOf(state("""{"giveaway":{"open":false,"count":3}}""")))
        val closed = giveawayOf(state("""{"giveaway":{"open":true,"taking":false,"count":1}}"""))!!
        assertEquals("Giveaway: 1 entry. Entries are closed.", giveawayLine(closed))
        assertEquals("", giveawayWinner(closed))
    }
}
