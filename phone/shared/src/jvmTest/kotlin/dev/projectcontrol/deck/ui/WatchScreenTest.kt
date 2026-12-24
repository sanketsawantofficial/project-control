package dev.projectcontrol.deck.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.watch.WATCH_HELLO
import dev.projectcontrol.deck.watch.WATCH_MIC
import dev.projectcontrol.deck.watch.WatchDeck
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The watch's screen: what's missing says so with a way on, and a warning's answer is right under it. */
@OptIn(ExperimentalTestApi::class)
class WatchScreenTest {
    @Test
    fun aWatchWithoutItsPcSaysSoAndTriesAgain() = runDesktopComposeUiTest(227, 227) {
        val sent = mutableListOf<String>()
        var deck by mutableStateOf(WatchDeck.Waiting)
        var noPhone by mutableStateOf(false)
        setContent { WatchScreen(deck, noPhone) { path, _ -> sent += path } }
        onNodeWithText("Reaching your PC…").assertExists()
        assertTrue(onAllNodesWithText("Try again").fetchSemanticsNodes().isEmpty(), "it is trying already")
        deck = deck.copy(paired = true, trying = false)
        waitForIdle()
        onNodeWithText("Can't reach your PC. Is it on?").assertExists()
        onNodeWithText("Try again").performClick()
        noPhone = true
        waitForIdle()
        onNodeWithText("No phone in reach").assertExists()
        onNodeWithText("Try again").performClick()
        assertEquals(listOf(WATCH_HELLO, WATCH_HELLO), sent)
    }

    @Test
    fun aMutedMicsAnswerComesRightUnderTheWarning() = runDesktopComposeUiTest(227, 227) {
        val sent = mutableListOf<String>()
        val warned = WatchDeck(
            connected = true, live = true, micMuted = true, hasPanic = true, keys = emptyList(), note = null,
            warning = "You're talking, but your mic is muted",
        )
        setContent { WatchScreen(warned, false) { path, _ -> sent += path } }
        val mic = onNodeWithText("Tap to unmute", useUnmergedTree = true)
        assertTrue(mic.fetchSemanticsNode().boundsInRoot.bottom <= 227f, "in sight without scrolling")
        mic.performClick()
        assertEquals(listOf(WATCH_MIC), sent)
    }
}
