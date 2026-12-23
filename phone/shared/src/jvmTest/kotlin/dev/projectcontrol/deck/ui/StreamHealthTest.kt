package dev.projectcontrol.deck.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * The stream's health (owner's pick, 16 Dec): the PC's warnings about dropped frames, a
 * falling speed, nothing sent or reconnecting show in a slim banner over the keys that
 * Hide puts away, and in the wide tablet's Live panel beside the keys.
 */
@OptIn(ExperimentalTestApi::class)
class StreamHealthTest {
    private val dropping = "Dropping frames: 4.0% in the last 10 seconds. Your upload may be struggling; a lower bitrate in OBS helps."

    private val deck = readDeck(
        Json.parseToJsonElement(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true,
             "pages": [{"id": "p1", "name": "Scenes", "keys": [
               {"id": "k1", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true}
             ]}], "bar": []}
            """,
        ).jsonObject,
    )!!

    private val live = Json.parseToJsonElement(
        """{"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux"}""",
    ).jsonObject

    private val numbers = Json.parseToJsonElement(
        """{"liveFor": 3725, "dropped": 12, "frames": 3000, "kbps": 5980, "cpu": 14}""",
    ).jsonObject

    @Test
    fun theStreamsWarningsComeApartFromMicGuardsMostUrgentFirst() {
        val alerts = mapOf(
            "mic_guard" to "You're talking, but your mic is muted",
            "stream_dropped" to dropping,
            "stream_reconnecting" to "OBS lost the stream server and is trying to reconnect.",
        )
        assertEquals(listOf("mic_guard"), guardAlerts(alerts).keys.toList())
        assertEquals(listOf("stream_reconnecting", "stream_dropped"), streamAlerts(alerts).map { it.first })
        assertEquals(listOf("stream_reconnecting"), streamAlerts(alerts, hidden = setOf("stream_dropped")).map { it.first })
    }

    @Test
    fun theLivePanelShowsOBSsFiguresOrDashes() {
        assertEquals(
            listOf("On air for" to "1:02:05", "Sending" to "5980 kbps", "Dropped frames" to "12 (0.4%)", "OBS's processor" to "14%"),
            liveFigures(numbers),
        )
        assertTrue(liveFigures(null).all { it.second == NO_NUMBER })
    }

    @Test
    fun aWideTabletOpensOnLiveWithoutChat() {
        assertEquals(SidePanel.Chat, firstPanel(hasChat = true, streaming = true))
        assertEquals(SidePanel.Live, firstPanel(hasChat = false, streaming = true))
        assertEquals(SidePanel.Work, firstPanel(hasChat = false, streaming = false))
    }

    @Test
    fun theWarningsAreInHindi() {
        assertEquals(
            "फ़्रेम छूट रहे हैं: पिछले 10 सेकंड में 4.0%। आपका अपलोड धीमा हो सकता है; OBS में कम बिटरेट से मदद मिलती है।",
            translate(dropping, Language.Hindi),
        )
        assertEquals(
            "भेजने की रफ़्तार 1,200 kbps पर आ गई (आम तौर पर 6,000 kbps)। आपका इंटरनेट व्यस्त हो सकता है।",
            translate("Sending speed fell to 1,200 kbps (usually 6,000 kbps). Your internet may be busy.", Language.Hindi),
        )
        assertEquals(
            "OBS ने 8 सेकंड से कुछ नहीं भेजा। अपना इंटरनेट देखें।",
            translate("OBS has sent nothing for 8 seconds. Check your internet.", Language.Hindi),
        )
        assertEquals(
            "OBS ने 15 मिनट से कुछ नहीं भेजा। अपना इंटरनेट देखें।",
            translate("OBS has sent nothing for 15 minutes. Check your internet.", Language.Hindi),
        )
    }

    @Test
    fun aWarningShowsOverTheKeysAndHideTakesItAway() {
        runDesktopComposeUiTest(390, 844) {
            setContent { DeckScreen(deck, live, onPress = {}, onPanic = {}, alerts = mapOf("stream_dropped" to dropping)) }
            waitForIdle()
            onNodeWithTag("stream-health").assertExists()
            onNodeWithText("Hide").performClick()
            waitForIdle()
            assertEquals(0, onAllNodesWithTag("stream-health").fetchSemanticsNodes().size)
        }
    }

    @Test
    fun aWideTabletHasTheLivePanelBesideTheKeys() {
        runDesktopComposeUiTest(1280, 800) {
            setContent {
                DeckScreen(deck, live, onPress = {}, onPanic = {}, alerts = mapOf("stream_dropped" to dropping), numbers = numbers)
            }
            waitForIdle()
            onNodeWithTag("live-panel").assertExists()
            onNodeWithText("Stream needs a look").assertExists()
            onNodeWithText("5980 kbps").assertExists()
        }
    }
}
