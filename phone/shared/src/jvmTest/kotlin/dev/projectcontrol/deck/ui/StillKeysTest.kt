package dev.projectcontrol.deck.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/**
 * Plan 5.20: a Mic Guard alert or the Levels panel lies over the keys. The keys never move
 * when one comes or goes, and a key under one takes no tap (a key jumping under a thumb
 * mid-stream is how the wrong scene goes out).
 */
@OptIn(ExperimentalTestApi::class)
class StillKeysTest {
    private val labels = listOf("Starting soon", "Gameplay", "Mic", "Save clip", "Record", "Break")

    private val deck = readDeck(
        Json.parseToJsonElement(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true,
             "pages": [{"id": "p1", "name": "Scenes", "keys": [
               {"id": "k1", "label": "Starting soon", "icon": "scene", "kind": "scene", "scene": "Starting soon", "needsObs": true},
               {"id": "k2", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true},
               {"id": "k3", "label": "Mic", "icon": "mic", "kind": "mute.toggle", "source": "Mic/Aux", "needsObs": true},
               {"id": "k4", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true},
               {"id": "k5", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true},
               {"id": "k6", "label": "Break", "icon": "clock", "kind": "break.timer", "needsObs": true}
             ]}], "bar": []}
            """,
        ).jsonObject,
    )!!

    private val state = Json.parseToJsonElement(
        """{"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "muted", "micName": "Mic/Aux",
            "scenes": ["Starting soon", "Gameplay"],
            "levels": [{"which": "mic", "name": "Mic/Aux", "muted": true, "volume": 80},
                       {"which": "desktop", "name": "Desktop Audio", "muted": false, "volume": 55}]}""",
    ).jsonObject

    private class Seen(val where: Map<String, Offset>, val pressed: List<String>)

    /** Where each key sits (dp), and which keys a tap at [tapAt] (dp) pressed. */
    private fun look(alerts: Map<String, String>, opensOn: String?, tapAt: Offset? = null): Seen {
        val pressed = mutableListOf<String>()
        val where = mutableMapOf<String, Offset>()
        runDesktopComposeUiTest(390, 844) {
            setContent {
                DeckScreen(deck, state, onPress = { key: Key -> pressed += key.label }, onPanic = {}, alerts = alerts, opensOn = opensOn)
            }
            waitForIdle()
            val scale = density.density
            for (label in labels) {
                val node = onAllNodes(
                    SemanticsMatcher("the key $label") { node ->
                        node.config.getOrNull(SemanticsProperties.ContentDescription)
                            ?.any { it == label || it.startsWith("$label, ") } == true
                    },
                ).fetchSemanticsNodes().firstOrNull() ?: continue
                where[label] = node.positionInRoot / scale
            }
            if (tapAt != null) {
                onRoot().performTouchInput { click(tapAt * scale) }
                waitForIdle()
            }
        }
        return Seen(where, pressed)
    }

    private val alert = mapOf("mic_guard" to "You're talking, but your mic is muted")

    /** Every key TalkBack still finds sits where it sat with nothing over the deck. */
    private fun stillPut(plain: Map<String, Offset>, now: Map<String, Offset>, said: String) {
        for ((label, at) in now) assertEquals(plain.getValue(label), at, "$said moved $label")
    }

    @Test
    fun keysStayPutUnderAnAlert() {
        val plain = look(emptyMap(), null).where
        assertEquals(labels.toSet(), plain.keys, "every key is on the screen")
        val underAlert = look(alert, null).where
        stillPut(plain, underAlert, "an alert")
        assertTrue("Starting soon" !in underAlert, "TalkBack still reads a key under the alert")
        assertTrue("Break" in underAlert, "a key mostly below the alert left TalkBack")
        assertTrue(underAlert.values.all { it.y > plain.values.minOf { o -> o.y } }, "a top-row key is still read under the alert")
    }

    /** Hand test, 23 Dec: Levels lay over the scene keys, and stayed there after a tap on Scenes. */
    @Test
    fun levelsTakesThePagesPlaceAndAPagesTabClosesIt() {
        val two = readDeck(
            Json.parseToJsonElement(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true, "bar": [],
                    "pages": [{"id": "p1", "name": "Scenes", "keys": [{"id": "k1", "label": "Gameplay", "icon": "scene", "kind": "scene", "scene": "Gameplay", "needsObs": true}]},
                              {"id": "p2", "name": "Controls", "keys": [{"id": "k2", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true}]}]}""",
            ).jsonObject,
        )!!
        val place = DeckPlace()
        runDesktopComposeUiTest(390, 844) {
            var away by mutableStateOf(false)
            setContent { if (!away) DeckScreen(two, state, onPress = {}, onPanic = {}, place = place) }
            waitForIdle()
            fun key(name: String) = onAllNodes(
                SemanticsMatcher("the key $name") { node ->
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.any { it == name || it.startsWith("$name, ") } == true
                },
            ).fetchSemanticsNodes().size
            assertEquals(1, key("Gameplay"))
            onAllNodesWithContentDescription("Levels")[0].performSemanticsAction(SemanticsActions.OnClick)
            waitForIdle()
            assertEquals(0, key("Gameplay"), "the keys are still under Levels")
            onNodeWithText("Desktop Audio").assertExists()
            // One tool at a time
            onAllNodesWithContentDescription("Plan")[0].performSemanticsAction(SemanticsActions.OnClick)
            waitForIdle()
            onNodeWithText("Desktop Audio").assertDoesNotExist()
            onAllNodesWithContentDescription("Levels")[0].performSemanticsAction(SemanticsActions.OnClick)
            waitForIdle()
            onAllNodesWithText("Scenes")[0].performSemanticsAction(SemanticsActions.OnClick)
            waitForIdle()
            assertEquals(1, key("Gameplay"), "a tap on Scenes left Levels over the keys")
            // Panic's sheet over the deck, then closed: the same page, not the first
            onAllNodesWithText("Controls")[0].performSemanticsAction(SemanticsActions.OnClick)
            waitForIdle()
            away = true
            waitForIdle()
            away = false
            waitForIdle()
            assertEquals(1, key("Record"), "the deck came back on another page")
        }
    }

    /** Beta.10's fixes tried on Android: Plan, Levels and Stats came in before the first page. */
    @Test
    fun theFirstPageStaysFirstInTheRowWhenObsAnswers() {
        val pages = listOf("Scenes", "Controls", "Camera", "Music", "Lights").mapIndexed { at, name ->
            """{"id": "p$at", "name": "$name", "keys": [{"id": "k$at", "label": "Key $at", "kind": "wait"}]}"""
        }.joinToString(",")
        val five = readDeck(
            Json.parseToJsonElement(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true, "bar": [], "usesObs": true, "pages": [$pages]}""",
            ).jsonObject,
        )!!
        val before = Json.parseToJsonElement("""{"obs": "connecting", "live": "false"}""").jsonObject
        runDesktopComposeUiTest(390, 844) {
            var now by mutableStateOf(before)
            setContent { DeckScreen(five, now, onPress = {}, onPanic = {}) }
            waitForIdle()
            fun scenes() = onAllNodesWithText("Scenes")[0].fetchSemanticsNode().positionInRoot.x / density.density
            val first = scenes()
            now = state
            waitForIdle()
            assertEquals(first, scenes(), 1f, "the first page moved along the row")
        }
    }

    /** Tried on Android, 23 Dec: "OBS can't pause this recording: its qu…" cut off what to change. */
    @Test
    fun aLongNoteIsReadWholeAndTheKeysStayWhereTheyAre() {
        val long = "Can't pause: OBS records at Same as stream (OBS Settings › Output)"
        runDesktopComposeUiTest(390, 844) {
            var note by mutableStateOf<String?>(null)
            setContent { DeckScreen(deck, state, onPress = {}, onPanic = {}, toast = note) }
            waitForIdle()
            fun firstKey() = onNodeWithTag("deck-area").fetchSemanticsNode().positionInRoot.y
            val still = firstKey()
            for (words in listOf("Recording paused", long)) {
                note = words
                waitForIdle()
                val shown = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
                val said = onAllNodesWithText(words, useUnmergedTree = true)[0].fetchSemanticsNode()
                said.config[androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult].action!!(shown)
                assertFalse(shown[0].hasVisualOverflow, "cut: $words")
                assertEquals(still, firstKey(), 0.5f, "the keys moved under: $words")
            }
        }
    }

    /** Beta.10's fixes tried on Android: paired in the PC's setup, the tour said "Tap the ringed key" over an empty page. */
    @Test
    fun theTourWaitsForTheFirstKey() {
        fun deckWith(keys: String) = readDeck(
            Json.parseToJsonElement(
                """{"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true, "bar": [], "pages": [{"id": "p1", "name": "Main", "keys": [$keys]}]}""",
            ).jsonObject,
        )!!
        runDesktopComposeUiTest(390, 844) {
            var now by mutableStateOf(deckWith(""))
            setContent { DeckScreen(now, state, onPress = {}, onPanic = {}, tourStep = 0) }
            waitForIdle()
            assertEquals(0, onAllNodesWithText(TOUR[0].second).fetchSemanticsNodes().size)
            assertEquals(1, onAllNodesWithText(NO_KEYS_YET).fetchSemanticsNodes().size)
            now = deckWith("""{"id": "k1", "label": "BRB", "kind": "wait"}""")
            waitForIdle()
            assertEquals(1, onAllNodesWithText(TOUR[0].second).fetchSemanticsNodes().size)
            assertEquals(0, onAllNodesWithText(NO_KEYS_YET).fetchSemanticsNodes().size)
        }
    }

    @Test
    fun theWarningsOwnButtonsStillWork() {
        val heard = mutableListOf<String>()
        runDesktopComposeUiTest(390, 844) {
            setContent {
                DeckScreen(
                    deck, state, onPress = { heard += "key" }, onPanic = {}, alerts = alert, opensOn = "levels",
                    onGuardUnmute = { heard += "unmute" }, onMeantIt = { heard += "meant" }, onGuardPause = { heard += "pause" },
                    onVolume = { which, _ -> heard += "volume $which" }, onMute = { which, _ -> heard += "mute $which" },
                )
            }
            waitForIdle()
            // The warning's own Unmute, not the one in Levels under it
            onNode(hasText("Unmute") and hasAnyAncestor(hasTestTag("deck-cover"))).performClick()
            onNodeWithText("Keep it muted").performClick()
            onNodeWithText("Pause 10 min").performClick()
            onAllNodesWithContentDescription("Louder")[0].performClick()
            onAllNodesWithText("Mute")[0].performClick()
            waitForIdle()
            // Every Levels card starts below the warning, none under it
            val warning = onNodeWithTag("deck-cover").fetchSemanticsNode().boundsInRoot
            for (name in listOf("Mic/Aux", "Desktop Audio")) {
                val card = onNodeWithText(name).fetchSemanticsNode().boundsInRoot
                assertTrue(card.top >= warning.bottom, "$name is under the warning")
            }
        }
        assertEquals(listOf("unmute", "meant", "pause", "volume mic", "mute desktop"), heard)
    }

    @Test
    fun aCoveredKeyTakesNoTap() {
        val plain = look(emptyMap(), null).where
        // The top row's first key: under the alert once it shows
        val first = plain.getValue("Starting soon") + Offset(30f, 30f)
        assertEquals(listOf("Starting soon"), look(emptyMap(), null, first).pressed, "a bare key answers a tap")
        val alert = mapOf("mic_guard" to "You're talking, but your mic is muted")
        val covered = look(alert, null, first).pressed
        assertTrue("Starting soon" !in covered, "a key under the alert took a tap: $covered")
    }
}
