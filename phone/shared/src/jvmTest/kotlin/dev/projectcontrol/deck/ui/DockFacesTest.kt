package dev.projectcontrol.deck.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runDesktopComposeUiTest
import androidx.compose.ui.text.TextLayoutResult
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** What the dock's buttons show: icon and text, text only or icon only (owner, 22 December 2026). */
@OptIn(ExperimentalTestApi::class)
class DockFacesTest {
    private val deck = readDeck(
        Json.parseToJsonElement(
            """{"type": "deck", "id": "d1", "profile": "Streaming", "panic": true, "bar": [],
                "pages": [{"id": "p1", "name": "Scenes", "keys": [{"id": "k1", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay"}]}]}""",
        ).jsonObject,
    )!!
    private val state = Json.parseToJsonElement("""{"type": "state", "obs": "connected", "mic": "on", "micName": "Mic/Aux"}""").jsonObject

    private fun ComposeUiTest.words(words: String): List<TextLayoutResult> =
        onAllNodes(hasText(words), useUnmergedTree = true).fetchSemanticsNodes().mapNotNull { node ->
            mutableListOf<TextLayoutResult>().also { node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(it) }.firstOrNull()
        }

    private fun at(width: Int, height: Int, text: Int, language: Language, options: PhoneOptions, look: ComposeUiTest.() -> Unit) =
        runDesktopComposeUiTest(width, height) {
            setContent {
                CompositionLocalProvider(LocalLanguage provides language) {
                    AtTextSize(text) { DeckScreen(deck, state, onPress = {}, onPanic = {}, options = options, textSize = text, language = language) }
                }
            }
            waitForIdle()
            onNodeWithContentDescription(translate("Panic: hide the stream", language)).assertExists("a screen reader hears what Panic does")
            look()
        }

    @Test
    fun panicStartsWithItsWordAndTheRestWithIcons() = at(390, 844, 100, Language.English, PhoneOptions()) {
        assertEquals(1, words("Panic").size)
        assertEquals(0, words("Mic on").size)
    }

    @Test
    fun eachPersonPicksIconTextOrBoth() {
        at(390, 844, 100, Language.English, PhoneOptions(barFace = Face.Words, panicFace = Face.Icon)) {
            assertEquals(0, words("Panic").size)
            assertEquals(1, words("Mic on").size)
        }
        at(390, 844, 100, Language.English, PhoneOptions(barFace = Face.Both, panicFace = Face.Words)) {
            assertEquals(1, words("Panic").size)
            assertEquals(1, words("Mic on").size)
        }
    }

    @Test
    fun aChoiceInSettingsSaysWhichIsChosen() = runDesktopComposeUiTest(390, 844) {
        setContent { DeckScreen(deck, state, onPress = {}, onPanic = {}, keySize = KeySize.Medium, opensOn = "look") }
        waitForIdle()
        onNodeWithText("Medium").assertIsSelected()
        onNodeWithText("Large").assertIsNotSelected()
        onNodeWithText("Same as the PC").assertIsSelected()
    }

    @Test
    fun theWordPanicIsNeverCut() {
        for ((width, height) in listOf(320 to 568, 390 to 844, 844 to 390, 1180 to 820)) {
            for (text in listOf(100, 200)) for (language in listOf(Language.English, Language.Hindi)) for (face in listOf(Face.Both, Face.Words)) {
                at(width, height, text, language, PhoneOptions(panicFace = face)) {
                    val word = words(translate("Panic", language)).firstOrNull()
                    val said = "$width x $height, $text%, ${language.name}, ${face.words}"
                    assertTrue(word != null, "$said: no word")
                    assertTrue(!word.didOverflowHeight && !word.isLineEllipsized(word.lineCount - 1) && word.lineCount == 1, "$said: cut at ${word.layoutInput.style.fontSize} in ${word.layoutInput.constraints}")
                }
            }
        }
    }
}
