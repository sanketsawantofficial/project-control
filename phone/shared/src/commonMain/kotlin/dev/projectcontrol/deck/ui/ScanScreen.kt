// The QR scanner's own frame and words over the camera (design audit, 22 December): the app's
// look and the app's text size, in the way the phone is held. The camera itself is Android's
// (ScanActivity).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The words over the camera. */
const val SCAN_WORDS = "Scan the QR code on your PC: Phones, Add a phone"

/** The frame's side: most of the screen's short side, so the code fits held at arm's length.
 *  The camera reads the same square. */
fun scanFrame(shortSide: Int): Int = (shortSide * 0.62f).toInt().coerceAtMost(360)

@Composable
fun ScanScreen(onCancel: () -> Unit, camera: @Composable () -> Unit = {}) {
    // The camera's picture fills the screen, under everything
    Box(Modifier.fillMaxSize(), propagateMinConstraints = true) { camera() }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val side = onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())
        val frame = scanFrame(minOf(maxWidth, maxHeight).value.toInt()).dp
        Frame(frame)
        // White on the shade in every look: what is behind it is the camera, not a page
        val words: @Composable (TextAlign) -> Unit = { align -> BasicText(t(SCAN_WORDS), style = TextRole.heading.copy(color = Color.White, textAlign = align)) }
        val cancel: @Composable () -> Unit = { Button("Cancel", CANCEL_BACK, Color.White, onCancel) }
        if (side) {
            // The words and Cancel beside the frame, where the thumb is
            Column(
                Modifier.align(Alignment.CenterEnd).fillMaxHeight().width((maxWidth - frame) / 2).safeDrawingPadding()
                    .padding(horizontal = Space.x5, vertical = Space.x4).verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(Space.x4, Alignment.CenterVertically),
            ) {
                words(TextAlign.Start)
                cancel()
            }
        } else {
            val above = (maxHeight - frame) / 2
            Box(
                Modifier.align(Alignment.TopCenter).fillMaxWidth().height(above).safeDrawingPadding().padding(horizontal = Space.x6, vertical = Space.x5),
                contentAlignment = Alignment.BottomCenter,
            ) { words(TextAlign.Center) }
            Box(
                Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(above).safeDrawingPadding().padding(Space.x6),
                contentAlignment = Alignment.BottomCenter,
            ) { cancel() }
        }
    }
}

/** A shade round the square and its four corners. */
@Composable
private fun Frame(side: Dp) {
    Canvas(Modifier.fillMaxSize().clearAndSetSemantics { }) {
        val s = side.toPx()
        val left = (size.width - s) / 2
        val top = (size.height - s) / 2
        drawRect(SHADE, size = Size(size.width, top))
        drawRect(SHADE, topLeft = Offset(0f, top + s), size = Size(size.width, size.height - top - s))
        drawRect(SHADE, topLeft = Offset(0f, top), size = Size(left, s))
        drawRect(SHADE, topLeft = Offset(left + s, top), size = Size(size.width - left - s, s))
        val arm = s / 6
        val thick = 4.dp.toPx()
        for ((x, inX) in listOf(left to 1f, left + s to -1f)) for ((y, inY) in listOf(top to 1f, top + s to -1f)) {
            drawLine(Color.White, Offset(x, y), Offset(x + arm * inX, y), thick, StrokeCap.Round)
            drawLine(Color.White, Offset(x, y), Offset(x, y + arm * inY), thick, StrokeCap.Round)
        }
    }
}

private val SHADE = Color.Black.copy(alpha = 0.6f)
private val CANCEL_BACK = Color.White.copy(alpha = 0.18f)
