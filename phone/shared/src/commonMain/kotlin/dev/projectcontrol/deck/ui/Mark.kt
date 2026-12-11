package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// The KreZ mark (plan 4.16, docs/design/logo/, scripts/logo.mjs): the owner's KZ, white
// bars with orange sweeps on the black tile, the same paths as the PC.
private val barPath = PathParser().parsePathString("M389 355H640L594 407Q586 416 572 416H408Q398 416 391 409L369 386Q366 382 370 378Z").toPath()
private val whitePath = PathParser().parsePathString("M192 153H256L219 272L342 153H424L287 290L232 338L207 313L175 416H111Z M511 221H602L464 356H389Z").toPath()
private val topPath = PathParser().parsePathString("M437 153H622Q644 153 634 175L602 217H373Z").toPath()
private val legPath = PathParser().parsePathString("M290 294L396 416H301L235 341Z").toPath()
private val amber = Color(0xFFFFC21A)
private val red = Color(0xFFFF4D00)

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        // The glyph is 80 % of the tile's width, centred
        val tile = 533f / 0.8f
        val u = this.size.width / tile
        drawRoundRect(Color(0xFF0C0C0E), cornerRadius = CornerRadius(this.size.width * 14f / 64f))
        translate(-(377.5f - tile / 2) * u, -(284.5f - tile / 2) * u) {
            scale(u, u, pivot = Offset.Zero) {
                drawPath(barPath, Brush.horizontalGradient(0.42f to Color.White, 0.7f to Color(0xFFFFB13B), 1f to red, startX = 366f, endX = 640f))
                drawPath(whitePath, Color.White)
                drawPath(topPath, Brush.linearGradient(listOf(amber, red), start = Offset(644f, 153f), end = Offset(373f, 217f)))
                drawPath(legPath, Brush.linearGradient(listOf(amber, red), start = Offset(235f, 294f), end = Offset(396f, 416f)))
            }
        }
    }
}
