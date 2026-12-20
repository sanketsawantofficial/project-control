package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** "Make this phone faster?" once, and What's new for a newer version (final design). */
class PhoneNotesTest {
    private fun json(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun saverIsSuggestedOnlyAfterThreeSlowFramesInARow() {
        assertFalse(drewSlowly(listOf(16, 17, 30, 16, 40, 41)))
        assertTrue(drewSlowly(listOf(16, 25, 30, 40, 16)))
        assertFalse(drewSlowly(emptyList()))
        val asked = PhoneOptions(saverAsked = true)
        assertTrue(decodeOptions(encodeOptions(asked)).saverAsked, "Not now never asks again")
    }

    @Test
    fun aNewerVersionShowsUntilLaterIsPressedForIt() {
        assertNull(newVersion(json("""{"live": false}""")))
        val found = newVersion(json("""{"update": {"version": "1.0.0-beta.8", "changes": ["Modes", "Arrange Home", "Look and feel", "A fourth"]}}"""))!!
        assertEquals("1.0.0-beta.8", found.version)
        assertEquals(listOf("Modes", "Arrange Home", "Look and feel"), found.changes)
        assertTrue(showNewVersion(found, mine = "1.0.0-beta.7", later = ""))
        assertFalse(showNewVersion(found, mine = "1.0.0-beta.8", later = ""), "this phone has it")
        assertFalse(showNewVersion(found, mine = "1.0.0-beta.7", later = "1.0.0-beta.8"), "Later hides it")
        assertTrue(showNewVersion(found.copy(version = "1.0.0-beta.9"), "1.0.0-beta.7", "1.0.0-beta.8"), "until the next one")
        val later = PhoneOptions(laterVersion = "1.0.0-beta.8")
        assertEquals("1.0.0-beta.8", decodeOptions(encodeOptions(later)).laterVersion)
    }
}
