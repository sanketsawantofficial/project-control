package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// The KreZ mark (plan 4.12, docs/design/logo/, scripts/logo.mjs): a bold K whose arm
// sweeps like the top of a Z, white on its black tile, the same paths as the PC.
internal const val MARK_PATH = "M13 12h11v40H13z M28 12h24v9L23 46.8V34.4L38 21H28z M29 36.7l8-7.1L52 52H39.3z"
private val markPath = PathParser().parsePathString(MARK_PATH).toPath()

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        val u = this.size.width / 64f
        drawRoundRect(Color(0xFF0B0B0E), cornerRadius = CornerRadius(14 * u))
        scale(u, u, pivot = androidx.compose.ui.geometry.Offset.Zero) { drawPath(markPath, Color(0xFFF4F4F8)) }
    }
}
