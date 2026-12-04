package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Page
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class BarPinsTest {
    private fun key(id: String, kind: String = "scene", hold: Boolean = false) = Key(id, id.uppercase(), "", kind, needsObs = false, hold = hold)

    private val deck = Deck(
        id = "d", name = "Streaming", decks = listOf("Streaming"),
        pages = listOf(Page("p", "Main", listOf(key("a"), key("b"), key("c"), key("f", "group"), key("end", "stream.stop", hold = true)))),
        bar = listOf(key("pc1")), hasPanic = true, usesObs = true,
    )

    @Test
    fun withoutAChoiceThePcsPinsShow() {
        assertEquals(listOf("pc1"), barKeys(deck, PageLayout()).map { it.id })
    }

    @Test
    fun thePhonePinsUpToTwoAndAFolderIsNeverOffered() {
        var layout = toggleBarPin(deck, PageLayout(), "a")
        assertEquals(listOf("pc1", "a"), barKeys(deck, layout).map { it.id })
        layout = toggleBarPin(deck, layout, "b")
        assertEquals(listOf("pc1", "a"), barKeys(deck, layout).map { it.id }, "a third waits")
        layout = toggleBarPin(deck, layout, "pc1")
        layout = toggleBarPin(deck, layout, "b")
        assertEquals(listOf("a", "b"), barKeys(deck, layout).map { it.id })
        assertEquals(false, barChoices(deck).any { it.kind == "group" || it.hold }, "no folder, no hold key")
    }

    @Test
    fun pinsAreKeptAndAKeyThatWentAwayIsDropped() {
        val layout = PageLayout(bar = listOf("a", "gone"))
        assertEquals(listOf("a"), barKeys(deck, layout).map { it.id })
        val back = decodeLayouts(encodeLayouts(mapOf("d" to layout)))["d"]!!
        assertEquals(listOf("a", "gone"), back.bar)
        assertNull(decodeLayouts(encodeLayouts(mapOf("d" to PageLayout())))["d"]!!.bar, "no choice stays no choice")
    }
}
