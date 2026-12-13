package dev.projectcontrol.deck.ui

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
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

    @Test
    fun keysStayPutUnderAnAlertAndLevels() {
        val plain = look(emptyMap(), null).where
        assertEquals(labels.toSet(), plain.keys, "every key is on the screen")
        val alert = mapOf("mic_guard" to "You're talking, but your mic is muted")
        assertEquals(plain, look(alert, null).where, "an alert moved the keys")
        assertEquals(plain, look(emptyMap(), "levels").where, "Levels moved the keys")
        assertEquals(plain, look(alert, "levels").where, "an alert and Levels moved the keys")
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
