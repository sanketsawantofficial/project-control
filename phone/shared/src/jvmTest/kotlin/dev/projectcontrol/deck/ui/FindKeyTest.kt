package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Page
import dev.projectcontrol.deck.model.Way
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals

/** Find a key (flow review item 46): by name, on any page and in folders. */
class FindKeyTest {
    private fun key(id: String, label: String, kind: String = "scene", hold: Boolean = false) =
        Key(id, label, "", kind, needsObs = false, hold = hold)

    private val sounds = key("f", "Sounds", "group").copy(pages = listOf(Page("fp", "Board", listOf(key("horn", "Air horn"), key("clap", "Clap")))))
    private val pages = listOf(
        Page("p1", "Main", listOf(key("cam", "Camera"), key("brb", "Be right back"), sounds, key("end", "End stream", "stream.stop", hold = true))),
        Page("p2", "Chat", listOf(key("hello", "Say hello"), key("mic", "Mic").copy(ways = listOf(Way("Mic", ""), Way("Unmute mic", ""))), key("blank", "", "none"))),
    )

    @Test
    fun nothingTypedFindsNothing() {
        assertEquals(emptyList(), findKeys(pages, "  "))
    }

    @Test
    fun namesThatStartWithTheWordsComeFirstAndCaseDoesNotMatter() {
        assertEquals(listOf("cam", "clap", "brb", "mic"), findKeys(pages, "C").map { it.key.id })
        assertEquals("brb", findKeys(pages, "right").single().key.id)
    }

    @Test
    fun keysInFoldersSayWhereTheyAre() {
        val horn = findKeys(pages, "horn").single()
        assertEquals("Sounds", horn.folder?.label)
        assertEquals("Sounds › Board", foundWhere(horn))
        assertEquals("Main", foundWhere(findKeys(pages, "camera").single()))
    }

    @Test
    fun aKeyIsFoundByEachOfItsTurnsAndABlankKeyNever() {
        assertEquals("mic", findKeys(pages, "unmute").single().key.id)
        assertEquals(emptyList(), findKeys(pages, "none"))
    }

    @Test
    fun aHoldKeyIsFoundButNeverRunFromTheList() {
        val end = findKeys(pages, "end stream").single()
        assertEquals(false, runsFromFind(end.key))
        assertEquals(true, runsFromFind(findKeys(pages, "camera").single().key))
    }

    @Test
    fun theWordsAreInHindi() {
        for (words in listOf("Find a key", "Type a key's name", "Keys in folders show up too.", "No key has that name.", "Hold it on its page")) {
            assertNotEquals(words, translate(words, Language.Hindi), words)
        }
    }
}
