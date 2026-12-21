package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Page
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals

class LookPagesTest {
    private val pages = listOf(Page("main", "Main", emptyList()), Page("vert", "Vertical", emptyList()), Page("talk", "Talk", emptyList()))

    private fun deck(order: List<String> = emptyList(), hide: Set<String> = emptySet()) =
        Deck("d1", "Streaming", emptyList(), pages, emptyList(), hasPanic = true, usesObs = true, tabOrder = order, hideTabs = hide)

    private fun ids(list: List<Tab>) = list.map { it.id }

    @Test
    fun soundsAndChatFollowThePagesAtFirst() {
        assertEquals(listOf("main", "vert", "talk", SOUNDS_TAB, CHAT_TAB), ids(pcTabs(deck(), pages, hasChat = true)))
    }

    @Test
    fun chatIsATabOnlyWithAChannel() {
        assertEquals(listOf("main", "vert", "talk", SOUNDS_TAB), ids(pcTabs(deck(), pages, hasChat = false)))
    }

    @Test
    fun thePcsOrderPutsThemAmongThePages() {
        val strip = pcTabs(deck(listOf("chat", "page", "sounds")), pages, hasChat = true)
        assertEquals(listOf(CHAT_TAB, "main", SOUNDS_TAB, "vert", "talk"), ids(strip))
    }

    private fun row(d: Deck, available: Set<String> = ROW_TOOLS.toSet()) =
        pcRow(d, pcTabs(d, pages, hasChat = true)) { it in available }.map {
            when (it) {
                is RowItem.OfTab -> it.tab.id
                is RowItem.Tool -> it.name
                RowItem.Line -> "|"
            }
        }

    @Test
    fun theToolsFollowALineWhenThePcSetsNoOrder() {
        assertEquals(listOf("main", "vert", "talk", SOUNDS_TAB, CHAT_TAB, "|", "preview", "plan", "focus", "levels", "stats"), row(deck()))
    }

    @Test
    fun toolsAndLinesSitWhereThePcPutThem() {
        val d = deck(listOf("page", "line", "plan", "page", "page", "sounds", "chat", "preview", "focus", "levels"))
        assertEquals(listOf("main", "|", "plan", "vert", "talk", SOUNDS_TAB, CHAT_TAB, "preview", "focus", "levels", "stats"), row(d))
    }

    @Test
    fun hiddenOrClosedToolsLeaveNoLoneLine() {
        val d = deck(listOf("page", "page", "page", "sounds", "chat", "line", "preview", "plan", "focus", "levels"), hide = setOf("plan", "focus"))
        assertEquals(listOf("main", "vert", "talk", SOUNDS_TAB, CHAT_TAB), row(d, available = setOf("plan", "focus")))
    }

    @Test
    fun hiddenOnThePcMeansNotThere() {
        assertEquals(listOf("main", "vert", "talk", CHAT_TAB), ids(pcTabs(deck(hide = setOf("sounds")), pages, hasChat = true)))
    }

    @Test
    fun theDeckMessageCarriesTheTabs() {
        val message = Json.parseToJsonElement(
            """{"type":"deck","id":"d1","profile":"Streaming","pages":[],"tabs":{"order":["sounds","page"],"hide":["chat"]}}""",
        ) as JsonObject
        val read = readDeck(message)!!
        assertEquals(listOf("sounds", "page"), read.tabOrder)
        assertEquals(setOf("chat"), read.hideTabs)
    }

    @Test
    fun anOldPhoneOrderOfPagesKeepsThePcsPlaceForSounds() {
        val strip = pcTabs(deck(listOf("page", "sounds")), pages, hasChat = false)
        val layout = PageLayout(order = listOf("talk", "main"))
        assertEquals(listOf("talk", SOUNDS_TAB, "vert", "main"), ids(orderedTabs(strip, layout)))
    }

    @Test
    fun movingATabStopsAtTheEnds() {
        val strip = pcTabs(deck(), pages, hasChat = true)
        val earlier = moveTab(strip, PageLayout(), SOUNDS_TAB, -1)
        assertEquals(listOf("main", "vert", SOUNDS_TAB, "talk", CHAT_TAB), ids(orderedTabs(strip, earlier)))
        assertEquals(earlier, moveTab(strip, earlier, "main", -1))
        assertEquals(earlier, moveTab(strip, earlier, CHAT_TAB, 1))
    }

    @Test
    fun theLastPageShowingCantBeHiddenButSoundsAndChatCan() {
        val strip = pcTabs(deck(), pages, hasChat = true)
        var layout = toggleTab(strip, PageLayout(), "vert")
        layout = toggleTab(strip, layout, "talk")
        assertEquals(layout, toggleTab(strip, layout, "main"))
        layout = toggleTab(strip, layout, SOUNDS_TAB)
        layout = toggleTab(strip, layout, CHAT_TAB)
        assertEquals(listOf("main"), ids(shownTabs(strip, layout)))
        assertEquals(setOf("talk", SOUNDS_TAB, CHAT_TAB), toggleTab(strip, layout, "vert").hidden)
    }

    @Test
    fun aPageAlwaysShowsEvenIfEveryPageWasHidden() {
        val strip = pcTabs(deck(), pages, hasChat = false)
        val layout = PageLayout(hidden = setOf("main", "vert", "talk"))
        assertEquals(listOf("main", SOUNDS_TAB), ids(shownTabs(strip, layout)))
    }

    @Test
    fun layoutsSurviveBeingKept() {
        val layouts = mapOf("d1" to PageLayout(listOf(CHAT_TAB, "main"), setOf("vert")))
        assertEquals(layouts, decodeLayouts(encodeLayouts(layouts)))
        assertEquals(emptyMap(), decodeLayouts("not json"))
        assertEquals(emptyMap(), decodeLayouts(null))
    }

    @Test
    fun textSizesGoFrom100To200() {
        assertEquals(listOf(100, 125, 150, 175, 200), TEXT_SIZES)
    }
}
