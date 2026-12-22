package dev.projectcontrol.deck.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.runDesktopComposeUiTest
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertTrue

/**
 * The build guide's sizes (section 10), each with every key size, then 200% text and
 * Hindi: every key keeps its height (96 dp at Large and Medium upright, 56 dp on its side and at Small and List)
 * and stays inside the screen's width. Measured from the laid-out screen, not worked out.
 */
@OptIn(ExperimentalTestApi::class)
class EverySizeTest {
    private val sizes = listOf(360 to 640, 390 to 844, 430 to 932, 844 to 390, 1180 to 820)
    private val labels = listOf("Starting soon", "Gameplay", "Mic", "Save clip", "Record")

    private val deck = readDeck(
        Json.parseToJsonElement(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming", "Work"], "panic": true,
             "pages": [{"id": "p1", "name": "Scenes", "keys": [
               {"id": "k1", "label": "Starting soon", "icon": "scene", "kind": "scene", "scene": "Starting soon", "needsObs": true},
               {"id": "k2", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true},
               {"id": "k3", "label": "Mic", "icon": "mic", "kind": "mute.toggle", "source": "Mic/Aux", "needsObs": true},
               {"id": "k4", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true},
               {"id": "k5", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true}
             ]}], "bar": []}
            """,
        ).jsonObject,
    )!!

    private val state = Json.parseToJsonElement(
        """{"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux",
            "scenes": ["Starting soon", "Gameplay"]}""",
    ).jsonObject

    private fun check(width: Int, height: Int, size: KeySize, text: Int, language: Language) {
        runDesktopComposeUiTest(width, height) {
            setContent {
                CompositionLocalProvider(LocalLanguage provides language) {
                    AtTextSize(text) {
                        DeckScreen(deck, state, onPress = {}, onPanic = {}, keySize = size, textSize = text, language = language)
                    }
                }
            }
            waitForIdle()
            // On its side three rows share the height (owner, 10 December 2026): 56 dp there
            val tall = if ((size == KeySize.Large || size == KeySize.Medium) && !onItsSide(width, height)) 96f else 56f
            val said = "$width x $height, ${size.name}, $text%, ${language.name}"
            var seen = 0
            for (label in labels) {
                val found = onAllNodes(
                    SemanticsMatcher("the key $label") { node ->
                        node.config.getOrNull(SemanticsProperties.ContentDescription)
                            ?.any { it == label || it.startsWith("$label, ") } == true
                    },
                ).fetchSemanticsNodes()
                val scale = density.density
                for (node in found) {
                    // The key's own size, not what the scrolling deck shows of it
                    val at = node.positionInRoot
                    val (left, top) = at.x / scale to at.y / scale
                    val right = left + node.size.width / scale
                    if (top >= height) continue // below the fold: the deck scrolls
                    seen++
                    val tallness = node.size.height / scale
                    assertTrue(tallness >= tall - 0.5f, "$said: $label is $tallness dp tall")
                    assertTrue(right <= width + 0.5f, "$said: $label ends at $right of $width")
                    assertTrue(left >= -0.5f, "$said: $label starts at $left")
                }
            }
            assertTrue(seen > 0, "$said: no key on screen")
            if (text > 100 && size != KeySize.List) wholeNames(said)
        }
    }

    /** Plan 5.27: at the largest text no key's name is cut, and no key outgrows its row. */
    private fun androidx.compose.ui.test.ComposeUiTest.wholeNames(said: String) {
        for (label in labels) {
            for (node in onAllNodes(androidx.compose.ui.test.hasText(label), useUnmergedTree = true).fetchSemanticsNodes()) {
                val laid = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
                node.config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)?.action?.invoke(laid)
                val name = laid.firstOrNull() ?: continue
                // (Not hasVisualOverflow: rounding a width down to whole pixels already counts there)
                assertTrue(!name.didOverflowHeight && !name.isLineEllipsized(name.lineCount - 1), "$said: $label is cut: ${name.lineCount} lines at ${name.layoutInput.style.fontSize}, ${name.size} in ${name.layoutInput.constraints}, wide ${name.didOverflowWidth}, high ${name.didOverflowHeight}, node ${node.size}")
            }
        }
        val keys = onAllNodes(
            SemanticsMatcher("a key") { node ->
                node.config.getOrNull(SemanticsProperties.ContentDescription)
                    ?.any { words -> labels.any { words == it || words.startsWith("$it, ") } } == true
            },
        ).fetchSemanticsNodes()
        for ((top, row) in keys.groupBy { it.positionInRoot.y.toInt() }) {
            val heights = row.map { it.size.height }
            assertTrue(heights.max() - heights.min() <= 2, "$said: the row at $top has keys of $heights px")
        }
    }

    @Test
    fun everySizeAndKeySize() {
        for ((width, height) in sizes) {
            for (size in KeySize.entries) check(width, height, size, 100, Language.English)
        }
    }

    @Test
    fun everySizeWith200PercentText() {
        for ((width, height) in sizes) {
            for (size in KeySize.entries) check(width, height, size, 200, Language.English)
        }
    }

    @Test
    fun everySizeInHindi() {
        for ((width, height) in sizes) {
            for (size in KeySize.entries) check(width, height, size, 100, Language.Hindi)
        }
    }
}
