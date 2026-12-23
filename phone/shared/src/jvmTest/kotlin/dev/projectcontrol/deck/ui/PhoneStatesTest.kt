package dev.projectcontrol.deck.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsConfiguration
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.model.SCENE_MISSING
import dev.projectcontrol.deck.model.Tone
import dev.projectcontrol.deck.model.keyState
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Plan 5.21, 5.22 and 5.14: the phone's icons and states, and what Not connected says. */
@OptIn(ExperimentalTestApi::class)
class PhoneStatesTest {
    private fun json(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun noScreenTypesTickOrArrowMarks() {
        // Marks are drawn icons: a typed ✓ ▲ ▼ looks different on every phone's font
        val folders = listOf(File("src/commonMain"), File("../androidApp/src/main"))
        val found = folders.flatMap { folder -> folder.walkTopDown().filter { it.extension == "kt" }.toList() }
        assertTrue(found.size > 10, "the phone's code wasn't found from ${File(".").absolutePath}")
        for (file in found) {
            file.readLines().forEachIndexed { at, line ->
                for (mark in listOf("✓", "▲", "▼")) {
                    assertTrue(mark !in line, "${file.path}:${at + 1} types $mark: draw Icon(\"check\") or Icon(\"down\") instead")
                }
            }
        }
    }

    @Test
    fun listViewAlwaysShowsAKeysName() {
        val deck = readDeck(
            json(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "panic": false, "bar": [],
                    "pages": [{"id": "p1", "name": "Clips", "keys": [
                      {"id": "k1", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "iconOnly": true, "needsObs": true}
                    ]}]}""",
            ),
        )!!
        val state = json("""{"type": "state", "obs": "connected", "live": false}""")
        runDesktopComposeUiTest(390, 844) {
            setContent { DeckScreen(deck, state, onPress = {}, onPanic = {}, keySize = KeySize.List) }
            waitForIdle()
            assertTrue(onAllNodesWithContentDescription("Save clip").fetchSemanticsNodes().isNotEmpty(), "List view dropped an icon-only key's name")
        }
    }

    @Test
    fun theLastDeckShowsAndTakesNoTapsWhileThePhoneReachesItsPc() {
        val deck = readDeck(
            json("""{"type": "deck", "id": "d1", "profile": "Streaming", "panic": true, "pages": [{"id": "p1", "name": "Clips", "keys": [{"id": "k1", "label": "Save clip", "icon": "scissors", "kind": "replay.save"}]}]}"""),
        )!!
        var pressed = 0
        runDesktopComposeUiTest(390, 844) {
            setContent { ReachingDeck("Reaching Studio PC…") { DeckScreen(deck, null, onPress = { pressed++ }, onPanic = { pressed++ }, toast = "Reaching Studio PC…") } }
            waitForIdle()
            onAllNodesWithContentDescription("Reaching Studio PC…").assertCountEquals(1)
            onRoot().performTouchInput { for (y in 0..8) { click(Offset(width * 0.2f, height * y / 8.5f)); click(Offset(width * 0.6f, height * y / 8.5f)) } }
            waitForIdle()
        }
        assertEquals(0, pressed, "a tap went to a PC that isn't there")
    }

    /** What TalkBack stops at says its name once: words of its own and the words drawn in it
     *  are both read ("BRB, BRB, button"; heard on the emulator, 23 Dec). */
    @Test
    fun aScreenReaderHearsEveryNameOnce() {
        val deck = readDeck(
            json(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "panic": true, "bar": ["mic", "panic"],
                    "pages": [
                      {"id": "p1", "name": "Scenes", "keys": [
                        {"id": "k1", "label": "BRB", "icon": "scene", "kind": "scene", "scene": "BRB", "needsObs": true},
                        {"id": "k2", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true},
                        {"id": "k3", "label": "Processor", "icon": "chip", "kind": "number.pc.processor"}]},
                      {"id": "p2", "name": "Work", "keys": [{"id": "k4", "label": "Lock", "icon": "lock", "kind": "lock"}]}]}""",
            ),
        )!!
        val state = json("""{"type": "state", "obs": "connected", "live": false, "scene": "BRB", "scenes": ["BRB"]}""")
        for (size in listOf(KeySize.Small, KeySize.List)) runDesktopComposeUiTest(390, 844) {
            setContent { DeckScreen(deck, state, onPress = {}, onPanic = {}, keySize = size) }
            waitForIdle()
            fun all(node: SemanticsNode): List<SemanticsNode> = listOf(node) + node.children.flatMap(::all)
            val nodes = onAllNodes(isRoot()).fetchSemanticsNodes().flatMap(::all).map { it.config }
            fun said(config: SemanticsConfiguration) = config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().joinToString()
            assertEquals(emptyList(), nodes.filter { SemanticsProperties.Text in it && said(it).isNotEmpty() }.map(::said), "$size: said twice")
            assertTrue(nodes.any { said(it) == "BRB, Showing" }, "$size: a key says its name and its state")
            val chosen = nodes.filter { it.getOrNull(SemanticsProperties.Role) == Role.Tab && it.getOrNull(SemanticsProperties.Selected) == true }
            assertEquals(listOf("Scenes"), chosen.map { it[SemanticsProperties.Text].joinToString() }.distinct(), "$size: the page you're on is said")
        }
    }

    private fun look(accent: String, day: Boolean) {
        Midnight.follow(JsonObject(mapOf("accent" to JsonPrimitive(accent))))
        Midnight.useDay(day)
    }

    @Test
    fun theChosenOptionAndLightKeyEdgesRead3To1() {
        try {
            for (accent in listOf("#F7931E", "#FFD60A", "#2F6BFF", "#1A1A2E", "#E9E9EE")) {
                for (day in listOf(false, true)) {
                    look(accent, day)
                    val chosen = Midnight.contrast(Midnight.chosenFill, Midnight.surface1)
                    assertTrue(chosen >= 3f, "accent $accent, day $day: the chosen option is $chosen to 1 on its track")
                    val tick = Midnight.contrast(Midnight.onChosen, Midnight.chosenFill)
                    assertTrue(tick >= 3f, "accent $accent, day $day: the tick is $tick to 1 on the chosen fill")
                }
            }
            look("#F7931E", true)
            val edge = Midnight.contrast(Midnight.keyEdge, Midnight.bg)
            assertTrue(edge >= 3f, "a Light key's edge is $edge to 1 on the page")
        } finally {
            Midnight.useDay(false)
            Midnight.follow(null)
        }
    }

    @Test
    fun aSceneObsDoesntHaveIsMarked() {
        val deck = readDeck(
            json(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "bar": [],
                    "pages": [{"id": "p1", "name": "Scenes", "keys": [
                      {"id": "k1", "label": "BRB", "icon": "scene", "kind": "scene", "scene": "BRB", "needsObs": true},
                      {"id": "k2", "label": "Game", "icon": "scene", "kind": "scene", "scene": "Game", "needsObs": true}
                    ]}]}""",
            ),
        )!!
        val (brb, game) = deck.pages.first().keys
        val withList = json("""{"obs": "connected", "scene": "Game", "scenes": ["Game", "Chat"]}""")
        assertEquals(SCENE_MISSING to Tone.Off, keyState(brb, withList))
        assertEquals("Showing" to Tone.Ok, keyState(game, withList))
        // No scene list yet: no claim either way (never guess)
        assertEquals("" to Tone.Neutral, keyState(brb, json("""{"obs": "connected", "scene": "Game"}""")))
    }

    @Test
    fun notConnectedSaysWhatToCheckAndOffersTheCable() {
        assertEquals(3, NOT_CONNECTED_CHECKS.size)
        runDesktopComposeUiTest(390, 844) {
            setContent {
                PairScreen(
                    "The app", "Not connected", "Can't reach your PC.", "Scan the QR code", {}, "Pair again", {},
                    icon = "studio", link = CABLE_LINK, checks = NOT_CONNECTED_CHECKS,
                )
            }
            waitForIdle()
            for (words in listOf("Your phone and PC are on the same Wi-Fi", "The app is open on the PC", NOT_CONNECTED_CHECKS[2], CABLE_LINK)) {
                assertTrue(onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty(), "Not connected doesn't show: $words")
            }
        }
    }

    @Test
    fun lookingForThePcCanBeCancelledAndItsLineStaysStillWithLightEffects() {
        var cancelled = false
        runDesktopComposeUiTest(390, 844) {
            setContent {
                // Still, so the screen settles: a moving line would keep this test waiting
                CompositionLocalProvider(LocalEffects provides false) {
                    PairScreen("The app", "Looking for your PC…", "On the same Wi-Fi.", null, {}, "Cancel", { cancelled = true }, busy = true)
                }
            }
            waitForIdle()
            onNodeWithText("Cancel").performClick()
        }
        assertTrue(cancelled, "Cancel did nothing while looking for the PC")
    }

    @Test
    fun micAuxStaysOnOneLine() {
        assertEquals("Mic/⁠Aux", keepTogether("Mic/Aux"))
        // Android's large text grows by its own curve: a name's size is measured, so no word
        // breaks inside ("Gamepla y" at the largest text, hand test, 23 Dec)
        val curved = { words: String, at: Float ->
            val wide = words.split(' ').maxOf { it.length } * (if (at > 12f) 0.62f * at else 0.75f * at)
            LabelFit(word = wide <= 85f, whole = words.length <= 22)
        }
        for (name in listOf("Gameplay", "Starting soon", "Just chatting", "Intermission")) {
            val (size, two) = fitLabel(name, 16f, 13f, 9f, curved)
            assertTrue(two && curved(name, size).word, "$name breaks at $size")
        }
    }
}
