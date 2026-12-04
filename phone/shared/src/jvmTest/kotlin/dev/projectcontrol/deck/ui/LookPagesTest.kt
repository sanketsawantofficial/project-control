package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Page
import kotlin.test.Test
import kotlin.test.assertEquals

class LookPagesTest {
    private val pages = listOf(Page("main", "Main", emptyList()), Page("music", "Music", emptyList()), Page("chat", "Chat", emptyList()))

    private fun names(list: List<Page>) = list.map { it.name }

    @Test
    fun noLayoutKeepsTheDecksOrder() {
        assertEquals(listOf("Main", "Music", "Chat"), names(arrangePages(pages, PageLayout())))
    }

    @Test
    fun theSavedOrderComesFirstAndNewPagesGoLast() {
        val layout = PageLayout(order = listOf("chat", "gone", "main"))
        assertEquals(listOf("Chat", "Main", "Music"), names(arrangePages(pages, layout)))
    }

    @Test
    fun hiddenPagesDontShowButNeverAllOfThem() {
        assertEquals(listOf("Main", "Chat"), names(arrangePages(pages, PageLayout(hidden = setOf("music")))))
        assertEquals(listOf("Main"), names(arrangePages(pages, PageLayout(hidden = setOf("main", "music", "chat")))))
    }

    @Test
    fun movingAPageStopsAtTheEnds() {
        val later = movePage(pages, PageLayout(), "main", 1)
        assertEquals(listOf("Music", "Main", "Chat"), names(orderedPages(pages, later)))
        assertEquals(later, movePage(pages, later, "music", -1))
        assertEquals(later, movePage(pages, later, "chat", 1))
    }

    @Test
    fun theLastPageShowingCantBeHidden() {
        var layout = togglePage(pages, PageLayout(), "music")
        layout = togglePage(pages, layout, "chat")
        assertEquals(setOf("music", "chat"), layout.hidden)
        assertEquals(layout, togglePage(pages, layout, "main"))
        assertEquals(setOf("chat"), togglePage(pages, layout, "music").hidden)
    }

    @Test
    fun layoutsSurviveBeingKept() {
        val layouts = mapOf("d1" to PageLayout(listOf("chat", "main"), setOf("music")))
        assertEquals(layouts, decodeLayouts(encodeLayouts(layouts)))
        assertEquals(emptyMap(), decodeLayouts("not json"))
        assertEquals(emptyMap(), decodeLayouts(null))
    }

    @Test
    fun textSizesGoFrom100To200() {
        assertEquals(listOf(100, 125, 150, 175, 200), TEXT_SIZES)
    }
}
