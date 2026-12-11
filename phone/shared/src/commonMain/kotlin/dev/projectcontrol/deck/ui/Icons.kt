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
    "alert" to "M12 3l10 18H2z M12 10v5 M12 18v.5",
    "app" to "M4 4h16v16H4z M4 9h16",
    "at" to "M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0 M16 12v1.5a2.5 2.5 0 0 0 5 0V12a9 9 0 1 0-3.5 7.1",
    "battery" to "M3 7h15v10H3z M21 10v4 M6.5 10v4 M10 10v4",
    "bell" to "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4z M10 21h4",
    "bellOff" to "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4z M10 21h4 M3 3l18 18",
    "blank" to "M3 4h18v12H3z M7 8h10v4H7z",
    "bolt" to "M13 2L4 14h7l-1 8 9-12h-7z",
    "bookmark" to "M6 3h12v18l-6-4-6 4z",
    "briefcase" to "M3 7h18v13H3z M8 7V4h8v3 M3 12h18",
    "brush" to "M18 3l3 3-9 9-3-3z M9 12c-3 0-5 2-5 5 0 1.5-1 2.5-2 3 4 1 9 0 10-5",
    "calculator" to "M5 3h14v18H5z M8 6h8v4H8z M8 14h1 M11.5 14h1 M15 14h1 M8 17.5h1 M11.5 17.5h1 M15 17.5h1",
    "calendar" to "M4 6h16v15H4z M4 10h16 M8 3v5 M16 3v5",
    "camera" to "M3 7h12v10H3z M15 10l6-3v10l-6-3",
    "cart" to "M3 4h2l2.5 11h10.5l2-8H6.5 M8.5 19.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0 M15 19.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0",
    "chart" to "M4 20V4 M4 20h16 M8 16v-4 M12 16V8 M16 16v-6",
    "chat" to "M4 5h16v11H9l-5 4z",
    "check" to "M5 12.5l4.5 4.5L19 7.5",
    "clipboard" to "M8 5H6v16h12V5h-2 M9 3h6v4H9z M9 12h6 M9 16h4",
    "clock" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M12 7v5l3 2",
    "close" to "M6 6l12 12 M18 6L6 18",
    "cloud" to "M7 18a4 4 0 0 1-.5-8A6 6 0 0 1 18 9a4.5 4.5 0 0 1-.5 9z",
    "code" to "M8 7l-5 5 5 5 M16 7l5 5-5 5 M14 4l-4 16",
    "coffee" to "M4 9h13v4a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z M17 10h1.5a2.5 2.5 0 0 1 0 5H16 M8 3v3 M12 3v3",
    "coin" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0 M12 6v12 M15 9.5c-.5-1-1.6-1.5-3-1.5-1.7 0-3 .8-3 2s1.3 1.7 3 2 3 .8 3 2-1.3 2-3 2c-1.4 0-2.5-.5-3-1.5",
    "copy" to "M8 8h12v12H8z M4 16V4h12",
    "crosshair" to "M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0 M12 2v6 M12 16v6 M2 12h6 M16 12h6",
    "crown" to "M3 8l4.5 4L12 5l4.5 7L21 8l-2 11H5z",
    "deselect" to "M4 4h3 M10 4h4 M17 4h3v3 M20 10v4 M20 17v3h-3 M14 20h-4 M7 20H4v-3 M4 14v-4 M4 7V4",
    "desktop" to "M3 4h18v12H3z M12 16v4 M8 20h8 M6 8h3 M6 11h3",
    "dice" to "M4 4h16v16H4z M7.7 8.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0 M14.7 8.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0 M11.2 12a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0 M7.7 15.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0 M14.7 15.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0",
    "down" to "M6 9l6 6 6-6",
    "download" to "M12 3v12 M7 10l5 5 5-5 M4 20h16",
    "edit" to "M4 20h4L19 9l-4-4L4 16z M13.5 6.5l4 4",
    "emoji" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M9 10h.01 M15 10h.01 M8 15c2 2 6 2 8 0",
    "eye" to "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "eyeOff" to "M3 3l18 18 M10.6 5.1A10 10 0 0 1 12 5c6 0 10 7 10 7a17 17 0 0 1-3.2 3.9 M6.6 6.6C3.9 8.4 2 12 2 12s4 7 10 7a9.6 9.6 0 0 0 4.4-1.1 M9.9 9.9a3 3 0 0 0 4.2 4.2",
    "fastForward" to "M13 6l8 6-8 6z M3 6l8 6-8 6z",
    "file" to "M6 3h8l4 4v14H6z M14 3v4h4",
    "film" to "M4 4h16v16H4z M8 4v16 M16 4v16 M4 8h4 M4 12h4 M4 16h4 M16 8h4 M16 12h4 M16 16h4",
    "filter" to "M4 5h16l-6 7v6l-4 2v-8z",
    "fit" to "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5 M8 8h8v8H8z",
    "flag" to "M5 21V4 M5 4h11l-2 4 2 4H5",
    "flame" to "M12 22a7 7 0 0 0 7-7c0-4-3-6-4-10-1.5 2-2 3.5-2 5-1-1-2-2-2.5-4C8 8.5 5 11 5 15a7 7 0 0 0 7 7z",
    "folder" to "M3 6h6l2 2h10v11H3z",
    "gamepad" to "M6 8h12a4 4 0 0 1 4 4v2a3 3 0 0 1-5.4 1.8L15 14H9l-1.6 1.8A3 3 0 0 1 2 14v-2a4 4 0 0 1 4-4z M7 10v4 M5 12h4 M15.5 11h.01 M17.5 13h.01",
    "gauge" to "M3 17a9 9 0 0 1 18 0 M12 17l4-6 M3 17h18",
    "gear" to "M12 2l2 2.5 3-.5 1 3 2.5 2-1 3 1 3-2.5 2-1 3-3-.5L12 22l-2-2.5-3 .5-1-3L3.5 15l1-3-1-3L6 7l1-3 3 .5z M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0",
    "ghost" to "M5 21V10a7 7 0 0 1 14 0v11l-2.3-2-2.3 2-2.4-2-2.4 2-2.3-2z M8.5 10.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0 M13.5 10.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0",
    "gift" to "M3 8h18v4H3z M5 12v9h14v-9 M12 8v13 M12 8c-1.5-3-5-4-5-1.5S10 8 12 8z M12 8c1.5-3 5-4 5-1.5S14 8 12 8z",
    "globe" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18 M12 3c3 3 3 15 0 18 M12 3c-3 3-3 15 0 18",
    "grid" to "M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z",
    "hand" to "M8 13V6a1.5 1.5 0 0 1 3 0v5 M11 11V4.5a1.5 1.5 0 0 1 3 0V11 M14 11V6a1.5 1.5 0 0 1 3 0v7 M17 12a1.5 1.5 0 0 1 3 0v2a7 7 0 0 1-7 7h-1a7 7 0 0 1-6-3.4L4 14a1.5 1.5 0 0 1 2.6-1.5L8 14",
    "hash" to "M5 9h15 M4 15h15 M10 3L8 21 M16 3l-2 18",
    "headphones" to "M4 18v-5a8 8 0 0 1 16 0v5 M4 15h3v5H4z M17 15h3v5h-3z",
    "heart" to "M12 20s-8-4.7-8-10.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8 2.5C20 15.3 12 20 12 20z",
    "help" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0 M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6 M12 17v.5",
    "home" to "M3 11l9-7 9 7 M5 9.5V20h14V9.5 M10 20v-6h4v6",
    "hourglass" to "M6 3h12 M6 21h12 M7 3v3l5 6-5 6v3 M17 3v3l-5 6 5 6v3",
    "image" to "M4 5h16v14H4z M4 16l5-5 4 4 2-2 5 5 M14 9a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0",
    "info" to "M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0 M12 11v6 M12 7.5v.5",
    "joystick" to "M9 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0 M12 9v6 M4 15h16v5H4z",
    "keyboard" to "M2 6h20v12H2z M6 10h1 M10 10h1 M14 10h1 M18 10h1 M7 14h10",
    "leave" to "M3 14c5-5 13-5 18 0l-2.5 2.5-3-1.5v-2.5c-2-.7-5-.7-7 0V15l-3 1.5z",
    "left" to "M15 6l-6 6 6 6",
    "levels" to "M4 21v-7 M4 10V3 M12 21v-9 M12 8V3 M20 21v-5 M20 12V3 M1 14h6 M9 8h6 M17 16h6",
    "lightbulb" to "M9 18h6 M10 21h4 M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z",
    "link" to "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1 M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
    "list" to "M9 6h11 M9 12h11 M9 18h11 M4 6h.01 M4 12h.01 M4 18h.01",
    "lock" to "M6 11h12v10H6z M8 11V7a4 4 0 0 1 8 0v4",
    "magnet" to "M6 3h4v8a2 2 0 0 0 4 0V3h4v8a6 6 0 0 1-12 0z M6 7h4 M14 7h4",
    "mail" to "M3 5h18v14H3z M3 6l9 7 9-7",
    "map" to "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z M9 4v14 M15 6v14",
    "maximize" to "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5",
    "medal" to "M6 15a6 6 0 1 0 12 0a6 6 0 1 0 -12 0 M7 3l3 6.5 M17 3l-3 6.5 M12 12.5v5",
    "mic" to "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3",
    "micOff" to "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3 M3 3l18 18",
    "minus" to "M5 12h14",
    "moon" to "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
    "move" to "M12 3v18 M3 12h18 M9 6l3-3 3 3 M9 18l3 3 3-3 M6 9l-3 3 3 3 M18 9l3 3-3 3",
    "music" to "M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "next" to "M9 6l6 6-6 6",
    "note" to "M5 3h10l4 4v14H5z M15 3v4h4 M8 12h8 M8 16h6",
    "paste" to "M9 3h6v3H9z M7 5H5v16h14V5h-2",
    "pause" to "M7 4h3v16H7z M14 4h3v16h-3z",
    "phoneCall" to "M5 3h4l2 5-2.5 1.5a11 11 0 0 0 6 6L16 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 5a2 2 0 0 1 2-2z",
    "pin" to "M9 3h6 M10 3v6l-3 4h10l-3-4V3 M12 13v8",
    "play" to "M7 4l13 8-13 8z",
    "playlist" to "M3 6h12 M3 11h12 M3 16h7 M15 14v6l5-3z",
    "plus" to "M12 5v14 M5 12h14",
    "pointer" to "M5 3l14 7-6 2-2 6z M13 12l5 5",
    "power" to "M12 3v9 M6.3 6.3a8 8 0 1 0 11.4 0",
    "present" to "M3 4h18v12H3z M12 16v5 M9 21h6",
    "previous" to "M15 6l-6 6 6 6",
    "printer" to "M7 9V3h10v6 M7 17H3v-6a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6h-4 M7 14h10v7H7z",
    "puzzle" to "M5 8h3.5a2.5 2.5 0 1 1 5 0H17v3.5a2.5 2.5 0 1 1 0 5V20h-3.5a2.5 2.5 0 1 0-5 0H5z",
    "radio" to "M3 9h18v11H3z M7 9l10-5 M7 14.5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0 M15 13h3 M15 16.5h3",
    "record" to "M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "redo" to "M15 14l5-5-5-5 M20 9H9a5 5 0 0 0 0 10h3",
    "repeat" to "M4 12V9a3 3 0 0 1 3-3h12 M16 3l3 3-3 3 M20 12v3a3 3 0 0 1-3 3H5 M8 21l-3-3 3-3",
    "rewind" to "M11 6l-8 6 8 6z M21 6l-8 6 8 6z",
    "right" to "M9 6l6 6-6 6",
    "rocket" to "M12 3c3 2 5 5.5 5 10l-2 3H9l-2-3c0-4.5 2-8 5-10z M10.5 10a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0 M7 13l-3 3v3l4-2 M17 13l3 3v3l-4-2 M10 19l2 3 2-3",
    "save" to "M5 4h11l3 3v13H5z M8 4v5h7V4 M8 14h8v6H8z",
    "scene" to "M3 5h18v12H3z M8 21h8 M12 17v4",
    "scissors" to "M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6",
    "screens" to "M2 5h12v9H2z M8 14v3 M5 17h6 M16 8h6v9h-6z",
    "screenshot" to "M4 8V4h4 M16 4h4v4 M20 16v4h-4 M8 20H4v-4 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    "search" to "M5 11a6 6 0 1 0 12 0a6 6 0 1 0-12 0 M15.5 15.5L20 20",
    "share" to "M4 12v7h16v-7 M12 3v12 M7 8l5-5 5 5",
    "shield" to "M12 3l8 3v6c0 5-3.5 8-8 9c-4.5-1-8-4-8-9V6z",
    "shuffle" to "M3 7h4l10 10h4 M3 17h4L17 7h4 M18 4l3 3-3 3 M18 14l3 3-3 3",
    "sign" to "M4 5h16v10H4z M8 15l-2 6 M16 15l2 6 M8 9h8",
    "skipBack" to "M19 5L9 12l10 7z M5 5v14",
    "skipNext" to "M5 5l10 7-10 7z M19 5v14",
    "skull" to "M12 3a8 8 0 0 0-8 8c0 2.8 1.4 4.5 3 5.5V20h10v-3.5c1.6-1 3-2.7 3-5.5a8 8 0 0 0-8-8z M7.5 11.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0 M13.5 11.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0 M10.5 20v-2 M13.5 20v-2",
    "sliders" to "M4 6h9 M17 6h3 M13 4v4 M4 12h3 M11 12h9 M7 10v4 M4 18h11 M19 18h1 M15 16v4",
    "snapLeft" to "M3 5h18v14H3z M12 5v14 M5.5 8h4v8h-4z",
    "snapRight" to "M3 5h18v14H3z M12 5v14 M14.5 8h4v8h-4z",
    "sound" to "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11",
    "soundOff" to "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11 M3 3l18 18",
    "star" to "M12 3l2.8 5.9 6.2.8-4.6 4.3 1.2 6.2L12 17.2l-5.6 3 1.2-6.2L3 9.7l6.2-.8z",
    "steps" to "M13 2L4 14h7l-1 8 9-12h-7z",
    "stop" to "M7 7h10v10H7z M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20",
    "stream" to "M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M4.9 4.9a10 10 0 0 0 0 14.2 M19.1 4.9a10 10 0 0 1 0 14.2",
    "streamOff" to "M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M3 3l18 18",
    "studio" to "M2 6h9v9H2z M13 6h9v9h-9z M7 19h10",
    "sun" to "M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0 M12 2v2 M12 20v2 M2 12h2 M20 12h2 M4.9 4.9l1.4 1.4 M17.7 17.7l1.4 1.4 M4.9 19.1l1.4-1.4 M17.7 6.3l1.4-1.4",
    "switch" to "M7 7h13 M16 3l4 4-4 4 M17 17H4 M8 13l-4 4 4 4",
    "sword" to "M20 4v4L10 18l-4-4L16 4z M5 13l6 6 M7.5 16.5L4 20",
    "tab" to "M3 8h7l2-3h9v14H3z",
    "tag" to "M3 3h8l10 10-8 8L3 11z M6.5 7.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0",
    "terminal" to "M3 4h18v16H3z M7 9l3 3-3 3 M12 15h5",
    "text" to "M4 6h16 M12 6v13 M8 19h8",
    "thumbsDown" to "M7 14V4H4v10z M7 14l4 7c1.5 0 2.5-1 2.5-2.5V15h5a2 2 0 0 0 2-2.3l-1.2-7A2 2 0 0 0 17.3 4H7",
    "thumbsUp" to "M7 10v10H4V10z M7 10l4-7c1.5 0 2.5 1 2.5 2.5V9h5a2 2 0 0 1 2 2.3l-1.2 7A2 2 0 0 1 17.3 20H7",
    "transform" to "M6 6h12v12H6z M3 3h4v4H3z M17 3h4v4h-4z M3 17h4v4H3z M17 17h4v4h-4z",
    "trash" to "M4 7h16 M10 11v6 M14 11v6 M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12 M9 7V4h6v3",
    "trophy" to "M8 4h8v5a4 4 0 0 1-8 0z M8 6H5a3 3 0 0 0 3.5 4 M16 6h3a3 3 0 0 1-3.5 4 M12 13v4 M8 20h8 M10 17h4v3h-4z",
    "undo" to "M9 14L4 9l5-5 M4 9h11a5 5 0 0 1 0 10h-3",
    "upload" to "M12 16V4 M7 9l5-5 5 5 M4 20h16",
    "user" to "M8 8a4 4 0 1 0 8 0a4 4 0 1 0 -8 0 M4 21a8 8 0 0 1 16 0",
    "users" to "M5 8a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0 M2 20a6.5 6.5 0 0 1 13 0 M15 4.5a3.5 3.5 0 0 1 0 7 M17 14a6.5 6.5 0 0 1 5 6",
    "vertical" to "M8 2h8a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z M10 6h4 M10 18h4",
    "volumeDown" to "M4 9h4l5-4v14l-5-4H4z M15 12h5",
    "volumeUp" to "M4 9h4l5-4v14l-5-4H4z M17 9v6 M14 12h6",
    "wifi" to "M2 9a15 15 0 0 1 20 0 M5 12.5a10 10 0 0 1 14 0 M8.5 16a5 5 0 0 1 7 0 M11 19.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0",
    "window" to "M3 5h18v14H3z M3 9h18",
    "zoomIn" to "M4 10.5a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0 M15.5 15.5L21 21 M10.5 7.5v6 M7.5 10.5h6",
    "zoomOut" to "M4 10.5a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0 M15.5 15.5L21 21 M7.5 10.5h6",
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
