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
internal const val MARK_PATH = "M7 15h5v5h-5z M22 15h5v5h-5z M32 15h25v5h-25z M7 20h5v5h-5z M22 20h5v5h-5z M52 20h5v5h-5z M7 25h5v5h-5z M17 25h5v5h-5z M47 25h5v5h-5z M7 30h10v5h-10z M42 30h5v5h-5z M7 35h5v5h-5z M17 35h5v5h-5z M37 35h5v5h-5z M7 40h5v5h-5z M22 40h5v5h-5z M32 40h5v5h-5z M7 45h5v5h-5z M22 45h5v5h-5z M32 45h25v5h-25z"
private val markPath = PathParser().parsePathString(MARK_PATH).toPath()

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        val u = this.size.width / 64f
        drawRoundRect(Color(0xFF0C0C0E), cornerRadius = CornerRadius(14 * u))
        scale(u, u, pivot = androidx.compose.ui.geometry.Offset.Zero) { drawPath(markPath, Color(0xFFFF6A1A)) }
    }
}
