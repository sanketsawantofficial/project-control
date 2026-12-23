package dev.projectcontrol.deck.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runDesktopComposeUiTest
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertTrue

/**
 * Every screen outside the deck's own keys, upright and on its side (plan 4.43): its buttons
 * are whole on the screen, not under the bottom edge. The sizes are what's left inside the
 * phone's bars. Measured from the laid-out screen.
 */
@OptIn(ExperimentalTestApi::class)
class SidewaysTest {
    private val sizes = listOf(640 to 312, 804 to 336, 915 to 388, 360 to 592, 412 to 867)

    private class Page(val name: String, val buttons: List<String>, val content: @Composable () -> Unit)

    private val deck = readDeck(
        Json.parseToJsonElement(
            """{"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true, "bar": [],
             "pages": [{"id": "p1", "name": "Scenes", "keys": [{"id": "k1", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true}]}]}""",
        ).jsonObject,
    )!!

    private val state = Json.parseToJsonElement(
        """{"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux", "scenes": ["Gameplay", "BRB"],
            "studio": true, "preview": "BRB"}""",
    ).jsonObject

    private val pages = listOf(
        Page("Reconnecting", listOf("Try again", "Pair again")) {
            PairScreen("App", "Reconnecting…", "Can't reach the PC. Check it's on and on the same Wi-Fi.\n\nTrying again by itself. You don't have to do anything.", "Try again", {}, "Pair again", {}, icon = "studio", link = CABLE_LINK, checks = NOT_CONNECTED_CHECKS)
        },
        Page("Lost the PC", listOf("Try again", "Pair again")) { LostPc(deck, "Check it's on and on the same Wi-Fi.", {}, {}) },
        Page("Pair", listOf("Scan the QR code", "Pair without the camera", "Skip for now")) {
            PairScreen("App", "Pair with your PC", "On your PC, open App, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi.", "Scan the QR code", {}, "Pair without the camera", {}, "Skip for now", {}, link = CABLE_LINK, step = "Step 3 of 3: pair with your PC")
        },
        Page("Forget", listOf("Keep it", "Forget and pair again")) {
            PairScreen("App", "Forget this PC?", "You'll need to scan the QR code on your PC again. Your deck stays on the PC.", "Keep it", {}, "Forget and pair again", {}, icon = "studio")
        },
        Page("No PC found", listOf("Look again", "Scan the QR code")) {
            PairScreen("App", "No PC found", "Check the PC is on, App is open, and both are on the same Wi-Fi. Some routers hide devices from each other: then scan the QR code.", "Look again", {}, "Scan the QR code", {}, link = CABLE_LINK)
        },
        Page("Looking for your PC", listOf("Cancel")) {
            PairScreen("App", "Looking for your PC…", "On the same Wi-Fi, with App open.", null, {}, "Cancel", {}, busy = true)
        },
        Page("QR scanner", listOf("Cancel")) { ScanScreen({}) },
        Page("Camera off", listOf("Allow the camera", "Pair without the camera", "Cancel")) { CameraOffScreen("App", {}, {}, {}) },
        Page("Sample deck", listOf("Pair with your PC")) { SampleScreen("App") {} },
        Page("Welcome", listOf("Get started", "See a sample deck first")) { WelcomeScreen("App", {}, {}) },
        Page("Your hand", listOf("Continue", "Skip")) { HandScreen(false, {}, KeySize.Medium, {}, true, {}, ScreenOn.Connected, {}, {}, {}) },
        Page("Clock", listOf("Deck")) { ClockScreen(state, null, {}, "Ranked games", "12:05", false) {} },
        Page("Helper", listOf("Undo Panic", "Panic", "Deck")) { HelperScreen(state, mapOf("mic_guard" to "You're talking, but your mic is muted"), true, {}, {}, {}, {}, {}, {}) {} },
        Page("Talk timer", listOf("Start slideshow", "Start timer", "Deck", "60 min")) { TalkScreen {} },
        Page("Countdown", listOf("Cancel")) { CheckScreen("App", emptyList(), emptyList(), GoLive.Counting(3), 3, {}, {}, {}, {}, {}, {}) },
        Page("Panic didn't reach the PC", listOf("Try again", "Close")) { PanicUnreached({}, {}) },
        Page("Tally", listOf("Tally off")) { TallyScreen("Gameplay", Tally.NoLink) {} },
        Page("Desk sign", listOf("Free", "Desk sign off")) { DeskSign("In a meeting") {} },
    )

    // The welcome screens at their fullest, lights and greeting included
    @BeforeTest
    fun christmas() { Season.pinned = 12 to 22 }

    @AfterTest
    fun plain() { Season.pinned = null }

    /** `whole`: in sight with nothing scrolled; otherwise a scroll can bring it there. */
    private fun check(page: Page, width: Int, height: Int, text: Int, language: Language, whole: Boolean) {
        runDesktopComposeUiTest(width, height) {
            // The job screens' clocks tick for ever, so the test moves the time itself
            mainClock.autoAdvance = false
            var open by mutableStateOf(true)
            setContent { CompositionLocalProvider(LocalLanguage provides language) { AtTextSize(text) { if (open) page.content() } } }
            mainClock.advanceTimeBy(200)
            for (english in page.buttons) {
                val words = translate(english, language)
                val said = "${page.name}, $width x $height, $text%, ${language.name}: $words"
                val node = onNode(hasText(words) and hasClickAction()).fetchSemanticsNode(said)
                val scale = density.density
                val left = node.positionInRoot.x / scale
                val right = left + node.size.width / scale
                assertTrue(left >= -0.5f && right <= width + 0.5f, "$said runs from $left to $right of $width")
                val tall = node.size.height / scale
                assertTrue(tall >= 43.5f, "$said is $tall dp tall")
                // What a scroll cuts off, or the screen's edge, isn't in sight
                val seen = node.boundsInRoot.height / scale
                val scroll = generateSequence(node.parent) { it.parent }.firstNotNullOfOrNull { it.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange) }
                val more = if (whole || scroll == null) 0f else (scroll.maxValue() - scroll.value()) / scale
                assertTrue(seen + more >= tall - 0.5f, "$said shows $seen dp of $tall, with $more dp to scroll")
            }
            open = false // a clock left running would keep the test open for ever
            mainClock.advanceTimeBy(100)
        }
    }

    @Test
    fun everyButtonIsInSight() {
        for (page in pages) for ((width, height) in sizes) check(page, width, height, 100, Language.English, whole = true)
    }

    @Test
    fun everyButtonIsInSightInHindi() {
        for (page in pages) for ((width, height) in sizes) check(page, width, height, 100, Language.Hindi, whole = true)
    }

    @Test
    fun everyButtonIsReachedWithBigText() {
        for (page in pages) for ((width, height) in sizes) check(page, width, height, 200, Language.English, whole = false)
    }

    /** Hand test, 23 Dec: on its side the Yes for undoing Panic was below the screen's edge. */
    @Test
    fun undoingPanicKeepsItsYesInSight() {
        val hidden = listOf(PanicItem(0, "Cut to BRB", true), PanicItem(1, "Muted Mic/Aux", true), PanicItem(2, "Hid Camera", true))
        for ((width, height) in sizes.filter { (w, h) -> onItsSide(w, h) }) runDesktopComposeUiTest(width, height) {
            setContent { PanicSheet(hidden, {}, {}, {}, {}) }
            fun whole(words: String) {
                val node = onNode(hasText(words) and hasClickAction()).fetchSemanticsNode(words)
                assertTrue(node.boundsInRoot.height >= node.size.height - 0.5f, "$words is cut off at $width x $height")
            }
            whole("Done")
            whole("Undo all")
            onNode(hasText("Undo all") and hasClickAction()).performClick()
            waitForIdle()
            whole("Yes, undo all")
            whole("Keep it hidden")
        }
    }

    /** On its side Preview keeps On air beside the pictures. */
    @Test
    fun previewKeepsOnAirInSight() {
        val page = Page("Preview", listOf("On air →")) { DeckScreen(deck, state, onPress = {}, onPanic = {}, previewOpen = true) }
        for ((width, height) in sizes.filter { (w, h) -> onItsSide(w, h) }) check(page, width, height, 100, Language.English, whole = true)
    }

    /** Turning the phone keeps what you were doing: a running talk, and an open Settings. */
    @Test
    fun turningKeepsYourPlace() {
        fun turned(content: @Composable () -> Unit, start: String?, stays: String) = runDesktopComposeUiTest(900, 900) {
            var side by mutableStateOf(false)
            var open by mutableStateOf(true)
            setContent {
                Box(contentAlignment = Alignment.TopStart) {
                    Box(if (side) Modifier.requiredSize(804.dp, 336.dp) else Modifier.requiredSize(360.dp, 780.dp)) { if (open) content() }
                }
            }
            mainClock.autoAdvance = false
            if (start != null) onNode(hasText(start) and hasClickAction()).performClick()
            for (turn in listOf(true, false)) {
                side = turn
                mainClock.advanceTimeBy(500)
                onNode(hasText(stays)).fetchSemanticsNode("$stays, on its side: $turn")
            }
            open = false
            mainClock.advanceTimeBy(100)
        }
        turned({ TalkScreen {} }, "Start timer", "Stop timer")
        turned({ DeckScreen(deck, state, onPress = {}, onPanic = {}, opensOn = "look") }, null, "While live")
    }
}
