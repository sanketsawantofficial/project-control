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

    @Test
    fun theBarFollowsThePage() {
        val own = Page("q", "Chat", listOf(key("x")), bar = listOf(key("x")))
        val perPage = deck.copy(pages = deck.pages + own)
        assertEquals(listOf("x"), barKeys(perPage, PageLayout(), own).map { it.id }, "the page's own pins")
        assertEquals(listOf("pc1"), barKeys(perPage, PageLayout(), perPage.pages[0]).map { it.id }, "else the deck's")
        assertEquals(listOf("a"), barKeys(perPage, PageLayout(bar = listOf("a")), own).map { it.id }, "the phone's own pins still win")
    }

    @Test
    fun keysInsideAFolderCanGoOnTheBarAndSayWhereTheyAre() {
        val folder = key("f", "group").copy(label = "Sounds", pages = listOf(Page("fp", "Sounds", listOf(key("horn"), key("stop", "stream.stop", hold = true)))))
        val withFolder = deck.copy(pages = listOf(Page("p", "Main", listOf(key("a"), folder))))
        val choices = barChoicesWhere(withFolder)
        assertEquals(listOf("pc1", "a", "horn"), choices.map { it.key.id }, "the folder's key, never the folder or a hold key")
        assertEquals("Sounds", choices.last().folder)
        val layout = toggleBarPin(withFolder, PageLayout(bar = emptyList()), "horn")
        assertEquals(listOf("horn"), barKeys(withFolder, layout).map { it.id })
    }
}
