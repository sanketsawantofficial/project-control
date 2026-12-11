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

// The KreZ mark (plan 4.12, docs/design/logo/, scripts/logo.mjs): a chunky, blocky KZ,
// pixel orange on its black tile (owner, 11 Dec), the same paths as the PC.
internal const val MARK_PATH = "M6 14h8v4h-8z M22 14h8v4h-8z M34 14h24v4h-24z M6 18h8v4h-8z M22 18h8v4h-8z M34 18h24v4h-24z M6 22h8v4h-8z M18 22h8v4h-8z M50 22h8v4h-8z M6 26h16v4h-16z M46 26h8v4h-8z M6 30h12v4h-12z M42 30h8v4h-8z M6 34h16v4h-16z M38 34h8v4h-8z M6 38h8v4h-8z M18 38h8v4h-8z M34 38h8v4h-8z M6 42h8v4h-8z M22 42h8v4h-8z M34 42h24v4h-24z M6 46h8v4h-8z M22 46h8v4h-8z M34 46h24v4h-24z"
private val markPath = PathParser().parsePathString(MARK_PATH).toPath()

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        val u = this.size.width / 64f
        drawRoundRect(Color(0xFF0C0C0E), cornerRadius = CornerRadius(14 * u))
        scale(u, u, pivot = androidx.compose.ui.geometry.Offset.Zero) { drawPath(markPath, Color(0xFFF7931E)) }
    }
}
