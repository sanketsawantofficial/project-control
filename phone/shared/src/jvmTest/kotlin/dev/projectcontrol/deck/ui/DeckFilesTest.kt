package dev.projectcontrol.deck.ui

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The deck screen in parts (plan 5.26): the dock, a key, the alerts and the settings sheet
 *  each have a file of their own, and no file of the phone's screens is over 800 lines. */
class DeckFilesTest {
    private val ui = File("src/commonMain/kotlin/dev/projectcontrol/deck/ui")

    @Test
    fun noScreenFileIsOver800Lines() {
        val files = ui.listFiles { file -> file.extension == "kt" }.orEmpty()
        assertTrue(files.size > 10, "the phone's screens are there")
        val long = files.filter { it.readLines().size > 800 }.map { "${it.name}: ${it.readLines().size} lines" }
        assertEquals(emptyList(), long, "split these into parts")
    }

    @Test
    fun eachPartOfTheDeckHasItsFile() {
        val parts = mapOf(
            "DeckDock.kt" to "fun BottomBar(",
            "DeckKey.kt" to "fun KeyTile(",
            "DeckAlerts.kt" to "fun AlertBanner(",
            "DeckSettings.kt" to "fun SettingsBody(",
            "DeckRow.kt" to "fun BottomSheet(",
        )
        for ((file, holds) in parts) {
            assertTrue(File(ui, file).readText().contains(holds), "$file holds $holds")
        }
    }
}
