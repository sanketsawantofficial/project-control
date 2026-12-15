package dev.projectcontrol.deck.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.chat.ChatLine
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * What TalkBack hears (plan 8.29): on every screen, everything a person can tap, hold,
 * slide or tick says what it is, and every key can be used without a finger gesture
 * (TalkBack users double tap, or double tap and hold, and can't drag or press-and-hold
 * where a gesture alone would do it).
 */
@OptIn(ExperimentalTestApi::class)
class TalkBackTest {
    private fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    private val deck = readDeck(
        json(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming", "Work"], "panic": true,
             "pages": [
              {"id": "p1", "name": "Scenes", "keys": [
                {"id": "k1", "label": "Starting soon", "icon": "scene", "kind": "scene", "scene": "Starting soon", "needsObs": true},
                {"id": "k2", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true},
                {"id": "k3", "label": "Mic", "icon": "mic", "kind": "mute.toggle", "source": "Mic/Aux", "needsObs": true},
                {"id": "k4", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true, "iconOnly": true},
                {"id": "k5", "label": "Go live", "icon": "stream", "kind": "stream.start", "needsObs": true, "hold": true, "iconOnly": true},
                {"id": "k6", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true,
                 "slots": {"long_press": {"label": "Pause recording"}, "double_tap": {"label": "Split recording"}}},
                {"id": "k7", "label": "Push to talk", "icon": "mic", "kind": "mic.push_to_talk"}
              ]},
              {"id": "p2", "name": "Work", "keys": [
                {"id": "w1", "label": "Copy", "icon": "copy", "kind": "work.copy", "iconOnly": true}
              ]}
             ],
             "bar": [], "plan": [{"name": "Intro", "minutes": 5}, {"name": "Ranked games", "minutes": 60}]}
            """,
        ),
    )!!

    private val live = json(
        """
        {"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux",
         "scenes": ["Starting soon", "Gameplay", "BRB"], "recording": true,
         "levels": [{"which": "mic", "name": "Mic/Aux", "muted": false, "volume": 82}, {"which": "desktop", "name": "Desktop Audio", "muted": false, "volume": 45}]}
        """,
    )

    private val sounds = listOf("Airhorn", "Applause").mapIndexed { i, name -> BoardSound("s$i", name) }

    private val keyLabels = listOf("Starting soon", "Gameplay", "Mic", "Save clip", "Go live", "Record", "Push to talk")

    /** The words TalkBack reads for a node: its description, its text and what's typed in it. */
    private fun words(node: SemanticsNode): String {
        val config = node.config
        return (
            config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
                config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text } +
                listOfNotNull(config.getOrNull(SemanticsProperties.EditableText)?.text)
            ).joinToString(" ").trim()
    }

    private val doing = SemanticsMatcher("something to tap, hold, slide or tick") { node ->
        val config = node.config
        SemanticsActions.OnClick in config || SemanticsActions.OnLongClick in config ||
            SemanticsActions.SetProgress in config || SemanticsActions.CustomActions in config ||
            SemanticsProperties.ToggleableState in config
    }

    /** What each screen gives TalkBack with no words, gathered so one run names them all. */
    private val silentEverywhere = mutableListOf<String>()

    private fun walk(name: String, width: Int = 390, height: Int = 844, content: @Composable () -> Unit) {
        runDesktopComposeUiTest(width, height) {
            setContent(content)
            waitForIdle()
            val nodes = onAllNodes(doing).fetchSemanticsNodes()
            assertTrue(nodes.isNotEmpty(), "$name: nothing to use")
            silentEverywhere += nodes.filter { words(it).isEmpty() }.map { node ->
                val actions = node.config.map { it.key.name }.joinToString()
                "$name, at ${node.positionInRoot} (${node.size}): $actions"
            }
        }
    }

    @Test
    fun everyScreenNamesWhatItsControlsDo() {
        // The name from product.toml, never typed
        val app = Regex("(?m)^APP_NAME = \"([^\"]+)\"").find(java.io.File("../../product.toml").readText())!!.groupValues[1]
        walk("the deck") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        for (size in KeySize.entries) walk("the deck at ${size.name}") { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = size) }
        walk("the deck on its side", width = 844, height = 390) { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        for (page in listOf("sounds", "look", "levels", "focus", "plan")) {
            walk("the $page page") { DeckScreen(deck, live, onPress = {}, onPanic = {}, sounds = sounds, opensOn = page) }
        }
        walk("chat") {
            DeckScreen(
                deck, live, onPress = {}, onPanic = {}, jobChat = true,
                chat = listOf(ChatLine("pixel_pat", "that clutch was unreal", "#B49CFF"), ChatLine("Asha K", "hi", "#7FAEFF", "youtube")),
            )
        }
        walk("Mic Guard's warning") {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, alerts = mapOf("mic_guard" to "You're talking, but your mic is muted"))
        }
        walk("the dock with tools") {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, sounds = sounds, options = PhoneOptions(dockTools = listOf("sounds", "levels")))
        }
        Midnight.useDay(true)
        try {
            walk("Light") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        } finally {
            Midnight.useDay(false)
        }
        walk("pairing") {
            PairScreen(app, "Pair with your PC", "Scan the QR code your PC shows.", "Scan the QR code", {}, "Pair without the camera", {}, "Skip for now", {})
        }
        walk("not connected") {
            PairScreen(app, "Not connected", "Lost the PC.", "Try again", {}, "Pair again", {}, icon = "studio")
        }
        walk("welcome") { WelcomeScreen(app, {}, {}) }
        walk("Panic") {
            PanicSheet(
                listOf(PanicItem(0, "Cut to BRB", true), PanicItem(1, "Muted Mic/Aux", true)),
                onBringBack = {}, onTryAgain = {}, onUndoAll = {}, onDone = {}, live = true,
            )
        }
        walk("the check") {
            CheckScreen(
                "Streaming",
                listOf(CheckItem("mic", "Your mic is muted", "unmute", "Unmute")),
                listOf("OBS Studio is connected"),
                GoLive.Checking, 3, {}, {}, {}, {}, {}, {},
            )
        }
        walk("the tour") { TourCard(0, {}, {}) }
        assertEquals(emptyList(), silentEverywhere.distinct(), "things TalkBack can use but can't name")
    }

    @Test
    fun everyKeyWorksWithoutAFingerGesture() {
        val seen = mutableSetOf<String>()
        for (size in KeySize.entries) {
            runDesktopComposeUiTest(390, 844) {
                setContent { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = size) }
                waitForIdle()
                for (label in keyLabels) {
                    val found = onAllNodes(
                        SemanticsMatcher("the key $label") { node ->
                            node.config.getOrNull(SemanticsProperties.ContentDescription)
                                ?.any { it == label || it.startsWith("$label, ") || it.startsWith("$label ") } == true
                        },
                    ).fetchSemanticsNodes()
                    // A key below the fold isn't drawn until the deck scrolls to it
                    if (found.isNotEmpty()) seen += label
                    for (node in found) {
                        val config = node.config
                        val usable = SemanticsActions.OnClick in config || SemanticsActions.OnLongClick in config ||
                            SemanticsActions.CustomActions in config
                        assertTrue(usable, "${size.name}: TalkBack can't use the key $label")
                    }
                }
            }
        }
        assertEquals(keyLabels.toSet(), seen, "keys TalkBack never found")
    }

    @Test
    fun aHoldKeyRunsOnlyOnTalkBacksHold() {
        val pressed = mutableListOf<String>()
        runDesktopComposeUiTest(390, 844) {
            setContent { DeckScreen(deck, live, onPress = { pressed += it.label }, onPanic = {}) }
            waitForIdle()
            val goLive = onAllNodes(
                SemanticsMatcher("Go live") { node ->
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.any { it.startsWith("Go live") } == true
                },
            ).fetchSemanticsNodes().first()
            val config = goLive.config
            // A double tap says how to use it, and runs nothing
            config[SemanticsActions.OnClick].action!!.invoke()
            waitForIdle()
            assertEquals(emptyList(), pressed, "a double tap on a hold key ran it")
            // Double tap and hold runs it
            config[SemanticsActions.OnLongClick].action!!.invoke()
            waitForIdle()
            assertEquals(listOf("Go live"), pressed)
        }
    }

    @Test
    fun aDialTakesALevelFromTalkBackOnAStep() {
        assertEquals(80, dialStep(82f, 5))
        assertEquals(85, dialStep(83f, 5))
        assertEquals(100, dialStep(140f, 10))
        assertEquals(0, dialStep(-4f, 1))
    }
}
