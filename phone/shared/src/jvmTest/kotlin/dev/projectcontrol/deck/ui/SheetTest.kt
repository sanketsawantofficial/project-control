package dev.projectcontrol.deck.ui

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.runDesktopComposeUiTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The sheet (ux-study, motion plan): Back closes it, and it comes and goes with or without motion. */
@OptIn(ExperimentalTestApi::class)
class SheetTest {
    private fun backClosesIt(moving: Boolean) = runDesktopComposeUiTest(390, 844) {
        var open by mutableStateOf(false)
        var back: (() -> Unit)? = null
        var backOn = false
        setContent {
            CompositionLocalProvider(
                LocalEffects provides moving,
                LocalBack provides { enabled, onBack ->
                    backOn = enabled
                    back = onBack
                },
            ) {
                BottomSheet(open, "Look and this phone", onClose = { open = false }) { BasicText("Key size") }
            }
        }
        waitForIdle()
        assertEquals(0, onAllNodesWithText("Key size").fetchSemanticsNodes().size, "closed: nothing shown")
        assertTrue(!backOn, "closed: Back is the app's own")
        open = true
        waitForIdle()
        assertEquals(1, onAllNodesWithText("Key size").fetchSemanticsNodes().size, "open")
        assertTrue(backOn, "open: Back is the sheet's")
        back!!()
        waitForIdle()
        assertTrue(!open, "Back closed it")
        assertEquals(0, onAllNodesWithText("Key size").fetchSemanticsNodes().size, "gone once it has left")
        assertTrue(!backOn, "closed again: Back is the app's own")
    }

    @Test
    fun backClosesTheSheetWithMotion() = backClosesIt(true)

    @Test
    fun backClosesTheSheetWithEffectsLight() = backClosesIt(false)
}
