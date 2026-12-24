// Screens of words and buttons, whichever way the phone is turned (plan 4.43): upright the
// buttons sit under the words; on its side they sit beside them. The words scroll when they
// don't fit, so a button is never pushed off the screen.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.coerceAtMost
import androidx.compose.ui.unit.dp

/** The buttons' column beside the words: 296 dp, or two fifths of a narrow screen. */
internal fun besideWidth(room: Dp): Dp = (room * 0.42f).coerceAtMost(296.dp)

/** A clock's numbers, already the biggest thing on the screen: they stay this size at every
 *  text size, so a time never breaks over two lines. */
@Composable
internal fun numberSize(size: Int): TextUnit = with(LocalDensity.current) { size.dp.toSp() }

/** Words that go on below the edge fade out there while there is more to scroll to: cut
 *  straight across, a sentence reads as finished. */
internal fun Modifier.fadeBelow(scroll: ScrollState): Modifier = this
    .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
    .drawWithContent {
        drawContent()
        if (scroll.canScrollForward) {
            val tall = 48.dp.toPx().coerceAtMost(size.height)
            drawRect(
                brush = Brush.verticalGradient(listOf(Color.Black, Color.Transparent), startY = size.height - tall, endY = size.height),
                topLeft = Offset(0f, size.height - tall),
                size = Size(size.width, tall),
                blendMode = BlendMode.DstIn,
            )
        }
    }

/**
 * `modifier` brings the page's colour and margins, so the room measured is what is really
 * left. `words` and `buttons` are told whether the phone is on its side. `centred`: the
 * words sit in the middle (a clock, a timer), not at the left.
 */
@Composable
internal fun WordsAndButtons(
    modifier: Modifier,
    buttons: @Composable ColumnScope.(side: Boolean) -> Unit,
    centred: Boolean = false,
    words: @Composable ColumnScope.(side: Boolean) -> Unit,
) {
    BoxWithConstraints(modifier.fillMaxSize()) {
        val side = onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())
        val across = if (centred) Alignment.CenterHorizontally else Alignment.Start
        if (side) {
            val beside = besideWidth(maxWidth)
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(Space.x6)) {
                val more = rememberScrollState()
                Column(
                    Modifier.weight(1f).fillMaxHeight().fadeBelow(more).verticalScroll(more),
                    verticalArrangement = Arrangement.Center, horizontalAlignment = across,
                ) { words(true) }
                Column(
                    Modifier.width(beside).fillMaxHeight().verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(Space.x3, Alignment.CenterVertically),
                ) { buttons(true) }
            }
        } else {
            Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(Space.x3)) {
                val more = rememberScrollState()
                Column(
                    Modifier.weight(1f).fillMaxWidth().fadeBelow(more).verticalScroll(more),
                    verticalArrangement = if (centred) Arrangement.Center else Arrangement.Top, horizontalAlignment = across,
                ) { words(false) }
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.x3)) { buttons(false) }
            }
        }
    }
}
