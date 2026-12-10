// The outline icons keys show, on a 24-unit grid, drawn with round 1.8-unit lines: the
// same list as the PC app's (pc/app/src/icons.rs). tests/apps.test.mjs fails if they differ.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

val ICONS: Map<String, String> = mapOf(
    "app" to "M4 4h16v16H4z M4 9h16",
    "blank" to "M3 4h18v12H3z M7 8h10v4H7z",
    "camera" to "M3 7h12v10H3z M15 10l6-3v10l-6-3",
    "chat" to "M4 5h16v11H9l-5 4z",
    "check" to "M5 12.5l4.5 4.5L19 7.5",
    "clock" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M12 7v5l3 2",
    "coffee" to "M4 9h13v4a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z M17 10h1.5a2.5 2.5 0 0 1 0 5H16 M8 3v3 M12 3v3",
    "copy" to "M8 8h12v12H8z M4 16V4h12",
    "deselect" to "M4 4h3 M10 4h4 M17 4h3v3 M20 10v4 M20 17v3h-3 M14 20h-4 M7 20H4v-3 M4 14v-4 M4 7V4",
    "desktop" to "M3 4h18v12H3z M12 16v4 M8 20h8 M6 8h3 M6 11h3",
    "down" to "M6 9l6 6 6-6",
    "edit" to "M4 20h4L19 9l-4-4L4 16z M13.5 6.5l4 4",
    "emoji" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M9 10h.01 M15 10h.01 M8 15c2 2 6 2 8 0",
    "eye" to "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "eyeOff" to "M3 3l18 18 M10.6 5.1A10 10 0 0 1 12 5c6 0 10 7 10 7a17 17 0 0 1-3.2 3.9 M6.6 6.6C3.9 8.4 2 12 2 12s4 7 10 7a9.6 9.6 0 0 0 4.4-1.1 M9.9 9.9a3 3 0 0 0 4.2 4.2",
    "file" to "M6 3h8l4 4v14H6z M14 3v4h4",
    "filter" to "M4 5h16l-6 7v6l-4 2v-8z",
    "fit" to "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5 M8 8h8v8H8z",
    "flag" to "M5 21V4 M5 4h11l-2 4 2 4H5",
    "folder" to "M3 6h6l2 2h10v11H3z",
    "gamepad" to "M6 8h12a4 4 0 0 1 4 4v2a3 3 0 0 1-5.4 1.8L15 14H9l-1.6 1.8A3 3 0 0 1 2 14v-2a4 4 0 0 1 4-4z M7 10v4 M5 12h4 M15.5 11h.01 M17.5 13h.01",
    "gauge" to "M3 17a9 9 0 0 1 18 0 M12 17l4-6 M3 17h18",
    "globe" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18 M12 3c3 3 3 15 0 18 M12 3c-3 3-3 15 0 18",
    "grid" to "M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z",
    "hand" to "M8 13V6a1.5 1.5 0 0 1 3 0v5 M11 11V4.5a1.5 1.5 0 0 1 3 0V11 M14 11V6a1.5 1.5 0 0 1 3 0v7 M17 12a1.5 1.5 0 0 1 3 0v2a7 7 0 0 1-7 7h-1a7 7 0 0 1-6-3.4L4 14a1.5 1.5 0 0 1 2.6-1.5L8 14",
    "headphones" to "M4 18v-5a8 8 0 0 1 16 0v5 M4 15h3v5H4z M17 15h3v5h-3z",
    "hourglass" to "M6 3h12 M6 21h12 M7 3v3l5 6-5 6v3 M17 3v3l-5 6 5 6v3",
    "keyboard" to "M2 6h20v12H2z M6 10h1 M10 10h1 M14 10h1 M18 10h1 M7 14h10",
    "leave" to "M3 14c5-5 13-5 18 0l-2.5 2.5-3-1.5v-2.5c-2-.7-5-.7-7 0V15l-3 1.5z",
    "left" to "M15 6l-6 6 6 6",
    "levels" to "M4 21v-7 M4 10V3 M12 21v-9 M12 8V3 M20 21v-5 M20 12V3 M1 14h6 M9 8h6 M17 16h6",
    "list" to "M9 6h11 M9 12h11 M9 18h11 M4 6h.01 M4 12h.01 M4 18h.01",
    "lock" to "M6 11h12v10H6z M8 11V7a4 4 0 0 1 8 0v4",
    "magnet" to "M6 3h4v8a2 2 0 0 0 4 0V3h4v8a6 6 0 0 1-12 0z M6 7h4 M14 7h4",
    "maximize" to "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5",
    "mic" to "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3",
    "micOff" to "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3 M3 3l18 18",
    "move" to "M12 3v18 M3 12h18 M9 6l3-3 3 3 M9 18l3 3 3-3 M6 9l-3 3 3 3 M18 9l3 3-3 3",
    "music" to "M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "next" to "M9 6l6 6-6 6",
    "paste" to "M9 3h6v3H9z M7 5H5v16h14V5h-2",
    "pin" to "M9 3h6 M10 3v6l-3 4h10l-3-4V3 M12 13v8",
    "plus" to "M12 5v14 M5 12h14",
    "pointer" to "M5 3l14 7-6 2-2 6z M13 12l5 5",
    "present" to "M3 4h18v12H3z M12 16v5 M9 21h6",
    "previous" to "M15 6l-6 6 6 6",
    "record" to "M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "redo" to "M15 14l5-5-5-5 M20 9H9a5 5 0 0 0 0 10h3",
    "right" to "M9 6l6 6-6 6",
    "save" to "M5 4h11l3 3v13H5z M8 4v5h7V4 M8 14h8v6H8z",
    "scene" to "M3 5h18v12H3z M8 21h8 M12 17v4",
    "scissors" to "M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6",
    "screens" to "M2 5h12v9H2z M8 14v3 M5 17h6 M16 8h6v9h-6z",
    "screenshot" to "M4 8V4h4 M16 4h4v4 M20 16v4h-4 M8 20H4v-4 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "search" to "M5 11a6 6 0 1 0 12 0a6 6 0 1 0-12 0 M15.5 15.5L20 20",
    "share" to "M4 12v7h16v-7 M12 3v12 M7 8l5-5 5 5",
    "shield" to "M12 3l8 3v6c0 5-3.5 8-8 9c-4.5-1-8-4-8-9V6z",
    "sign" to "M4 5h16v10H4z M8 15l-2 6 M16 15l2 6 M8 9h8",
    "sliders" to "M4 6h9 M17 6h3 M13 4v4 M4 12h3 M11 12h9 M7 10v4 M4 18h11 M19 18h1 M15 16v4",
    "snapLeft" to "M3 5h18v14H3z M12 5v14 M5.5 8h4v8h-4z",
    "snapRight" to "M3 5h18v14H3z M12 5v14 M14.5 8h4v8h-4z",
    "sound" to "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11",
    "soundOff" to "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11 M3 3l18 18",
    "steps" to "M13 2L4 14h7l-1 8 9-12h-7z",
    "stop" to "M7 7h10v10H7z M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20",
    "stream" to "M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M4.9 4.9a10 10 0 0 0 0 14.2 M19.1 4.9a10 10 0 0 1 0 14.2",
    "streamOff" to "M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M3 3l18 18",
    "studio" to "M2 6h9v9H2z M13 6h9v9h-9z M7 19h10",
    "switch" to "M7 7h13 M16 3l4 4-4 4 M17 17H4 M8 13l-4 4 4 4",
    "tab" to "M3 8h7l2-3h9v14H3z",
    "text" to "M4 6h16 M12 6v13 M8 19h8",
    "transform" to "M6 6h12v12H6z M3 3h4v4H3z M17 3h4v4h-4z M3 17h4v4H3z M17 17h4v4h-4z",
    "trash" to "M4 7h16 M10 11v6 M14 11v6 M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12 M9 7V4h6v3",
    "undo" to "M9 14L4 9l5-5 M4 9h11a5 5 0 0 1 0 10h-3",
    "upload" to "M12 16V4 M7 9l5-5 5 5 M4 20h16",
    "vertical" to "M8 2h8a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z M10 6h4 M10 18h4",
    "volumeDown" to "M4 9h4l5-4v14l-5-4H4z M15 12h5",
    "volumeUp" to "M4 9h4l5-4v14l-5-4H4z M17 9v6 M14 12h6",
    "window" to "M3 5h18v14H3z M3 9h18",
)

/** The path of the icon with this name, or the plain app icon when there is none. */
fun iconPath(name: String): String = ICONS[name] ?: ICONS.getValue("app")

/** A key colour's look, the same as the PC's (brand.md). Never red or green: those mean live and on. */
fun keyColour(name: String): Color? = when (name) {
    "purple" -> Color(0xFFB49CFF)
    "indigo" -> Color(0xFF7FAEFF)
    "teal" -> Color(0xFF4FD8C8)
    "orange" -> Color(0xFFFFA266)
    "pink" -> Color(0xFFFF8FCF)
    "sand" -> Color(0xFFE0C48F)
    else -> null
}

/** One outline icon. Decoration only: the key's words name it. */
@Composable
fun Icon(name: String, color: Color, size: Dp = 22.dp, modifier: Modifier = Modifier) {
    // A key's own picture, once the PC has sent it
    val picture = KeyPictures.of(name)
    if (picture != null) {
        androidx.compose.foundation.Image(
            picture,
            contentDescription = null,
            modifier = modifier.size(size + 6.dp).clip(androidx.compose.foundation.shape.RoundedCornerShape(6.dp)),
            contentScale = androidx.compose.ui.layout.ContentScale.Fit,
        )
        return
    }
    val path = remember(name) { PathParser().parsePathString(iconPath(name)).toPath() }
    Canvas(modifier.size(size)) {
        val unit = this.size.minDimension / 24f
        scale(unit, unit, pivot = androidx.compose.ui.geometry.Offset.Zero) {
            drawPath(path, color, style = Stroke(width = 1.8f, cap = StrokeCap.Round, join = StrokeJoin.Round))
        }
    }
}
