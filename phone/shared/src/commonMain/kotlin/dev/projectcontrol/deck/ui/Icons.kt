// The outline icons keys show, on a 24-unit grid, drawn with round 1.8-unit lines: the
// same list as the PC app's (pc/app/src/icons.rs). tests/apps.test.mjs fails if they differ.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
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
    "alert" to "M12.97 4.75L21.03 19.25Q22 21 20 21L4 21Q2 21 2.97 19.25L11.03 4.75Q12 3 12.97 4.75Z M12 10L12 15 M12 18L12 18.5",
    "app" to "M6 4L18 4Q20 4 20 6L20 18Q20 20 18 20L6 20Q4 20 4 18L4 6Q4 4 6 4Z M4 9L20 9",
    "at" to "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12 M16 12L16 13.5A2.5 2.5 0 0 0 21 13.5L21 12A9 9 0 1 0 17.5 19.1",
    "battery" to "M5 7L16 7Q18 7 18 9L18 15Q18 17 16 17L5 17Q3 17 3 15L3 9Q3 7 5 7Z M21 10L21 14 M6.5 10L6.5 14 M10 10L10 14",
    "bell" to "M6 14.59L6 11A6 6 0 0 1 18 11L18 14.59Q18 16 19 17L19 17Q20 18 18.59 18L5.41 18Q4 18 5 17L5 17Q6 16 6 14.59Z M10 21L14 21",
    "bellOff" to "M6 14.59L6 11A6 6 0 0 1 18 11L18 14.59Q18 16 19 17L19 17Q20 18 18.59 18L5.41 18Q4 18 5 17L5 17Q6 16 6 14.59Z M10 21L14 21 M3 3L21 21",
    "blank" to "M5 4L19 4Q21 4 21 6L21 14Q21 16 19 16L5 16Q3 16 3 14L3 6Q3 4 5 4Z M9 8L15 8Q17 8 17 10L17 10Q17 12 15 12L9 12Q7 12 7 10L7 10Q7 8 9 8Z",
    "bolt" to "M11.8 3.6L5.2 12.4Q4 14 6 14L9 14Q11 14 10.75 15.98L10.25 20.02Q10 22 11.2 20.4L17.8 11.6Q19 10 17 10L14 10Q12 10 12.25 8.02L12.75 3.98Q13 2 11.8 3.6Z",
    "bookmark" to "M8 3L16 3Q18 3 18 5L18 19Q18 21 16.34 19.89L13.66 18.11Q12 17 10.34 18.11L7.66 19.89Q6 21 6 19L6 5Q6 3 8 3Z",
    "briefcase" to "M5 7L19 7Q21 7 21 9L21 18Q21 20 19 20L5 20Q3 20 3 18L3 9Q3 7 5 7Z M8 7L8 5.5Q8 4 9.5 4L14.5 4Q16 4 16 5.5L16 7 M3 12L21 12",
    "brush" to "M19.41 4.41L19.59 4.59Q21 6 19.59 7.41L13.41 13.59Q12 15 10.59 13.59L10.41 13.41Q9 12 10.41 10.59L16.59 4.41Q18 3 19.41 4.41Z M9 12C6 12 4 14 4 17C4 18.5 3 19.5 2 20C6 21 11 20 12 15",
    "calculator" to "M7 3L17 3Q19 3 19 5L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z M10 6L14 6Q16 6 16 8L16 8Q16 10 14 10L10 10Q8 10 8 8L8 8Q8 6 10 6Z M8 14L9 14 M11.5 14L12.5 14 M15 14L16 14 M8 17.5L9 17.5 M11.5 17.5L12.5 17.5 M15 17.5L16 17.5",
    "calendar" to "M6 6L18 6Q20 6 20 8L20 19Q20 21 18 21L6 21Q4 21 4 19L4 8Q4 6 6 6Z M4 10L20 10 M8 3L8 8 M16 3L16 8",
    "camera" to "M5 7L13 7Q15 7 15 9L15 15Q15 17 13 17L5 17Q3 17 3 15L3 9Q3 7 5 7Z M15 10L19.21 7.89Q21 7 21 9L21 15Q21 17 19.21 16.11L15 14",
    "candyCane" to "M7 19.5L7 8A5 5 0 0 1 17 8L17 9Q17 10 16 10L15 10Q14 10 14 9L14 8A2 2 0 0 0 10 8L10 19.5Q10 21 8.5 21L8.5 21Q7 21 7 19.5Z M7 16.5L10 14.5 M7 12L10 10 M12 3L12 6 M15.54 4.46L13.41 6.59",
    "cart" to "M3 4L4 4Q5 4 5.22 4.98L7.06 13.05Q7.5 15 9.5 15L16 15Q18 15 18.49 13.06L19.51 8.94Q20 7 18 7L6.5 7 M8.5 19.5A1.5 1.5 0 1 0 11.5 19.5A1.5 1.5 0 1 0 8.5 19.5 M15 19.5A1.5 1.5 0 1 0 18 19.5A1.5 1.5 0 1 0 15 19.5",
    "chart" to "M4 20L4 4 M4 20L20 20 M8 16L8 12 M12 16L12 8 M16 16L16 10",
    "chat" to "M6 5L18 5Q20 5 20 7L20 14Q20 16 18 16L11 16Q9 16 7.44 17.25L5.56 18.75Q4 20 4 18L4 7Q4 5 6 5Z",
    "check" to "M5 12.5L8.09 15.59Q9.5 17 10.91 15.59L19 7.5",
    "clipboard" to "M8 5L7 5Q6 5 6 6L6 19Q6 21 8 21L16 21Q18 21 18 19L18 6Q18 5 17 5L16 5 M11 3L13 3Q15 3 15 5L15 5Q15 7 13 7L11 7Q9 7 9 5L9 5Q9 3 11 3Z M9 12L15 12 M9 16L13 16",
    "clock" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M12 7L12 10.2Q12 12 13.5 13L15 14",
    "close" to "M6 6L18 18 M18 6L6 18",
    "cloud" to "M7 18A4 4 0 0 1 6.5 10A6 6 0 0 1 18 9A4.5 4.5 0 0 1 17.5 18Z",
    "code" to "M8 7L4.41 10.59Q3 12 4.41 13.41L8 17 M16 7L19.59 10.59Q21 12 19.59 13.41L16 17 M14 4L10 20",
    "coffee" to "M6 9L15 9Q17 9 17 11L17 13A5 5 0 0 1 12 18L9 18A5 5 0 0 1 4 13L4 11Q4 9 6 9Z M17 10L18.5 10A2.5 2.5 0 0 1 18.5 15L16 15 M8 3L8 6 M12 3L12 6",
    "coin" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M12 6L12 18 M15 9.5C14.5 8.5 13.4 8 12 8C10.3 8 9 8.8 9 10S10.3 11.7 12 12S15 12.8 15 14S13.7 16 12 16C10.6 16 9.5 15.5 9 14.5",
    "copy" to "M10 8L18 8Q20 8 20 10L20 18Q20 20 18 20L10 20Q8 20 8 18L8 10Q8 8 10 8Z M4 16L4 6Q4 4 6 4L16 4",
    "crosshair" to "M4 12A8 8 0 1 0 20 12A8 8 0 1 0 4 12 M12 2L12 8 M12 16L12 22 M2 12L8 12 M16 12L22 12",
    "crown" to "M4.49 9.33L6.01 10.67Q7.5 12 8.58 10.32L10.92 6.68Q12 5 13.08 6.68L15.42 10.32Q16.5 12 17.99 10.67L19.51 9.33Q21 8 20.64 9.97L19.36 17.03Q19 19 17 19L7 19Q5 19 4.64 17.03L3.36 9.97Q3 8 4.49 9.33Z",
    "deselect" to "M4 4L7 4 M10 4L14 4 M17 4L18.5 4Q20 4 20 5.5L20 7 M20 10L20 14 M20 17L20 18.5Q20 20 18.5 20L17 20 M14 20L10 20 M7 20L5.5 20Q4 20 4 18.5L4 17 M4 14L4 10 M4 7L4 4",
    "desktop" to "M5 4L19 4Q21 4 21 6L21 14Q21 16 19 16L5 16Q3 16 3 14L3 6Q3 4 5 4Z M12 16L12 20 M8 20L16 20 M6 8L9 8 M6 11L9 11",
    "dice" to "M6 4L18 4Q20 4 20 6L20 18Q20 20 18 20L6 20Q4 20 4 18L4 6Q4 4 6 4Z M7.7 8.5A0.8 0.8 0 1 0 9.3 8.5A0.8 0.8 0 1 0 7.7 8.5 M14.7 8.5A0.8 0.8 0 1 0 16.3 8.5A0.8 0.8 0 1 0 14.7 8.5 M11.2 12A0.8 0.8 0 1 0 12.8 12A0.8 0.8 0 1 0 11.2 12 M7.7 15.5A0.8 0.8 0 1 0 9.3 15.5A0.8 0.8 0 1 0 7.7 15.5 M14.7 15.5A0.8 0.8 0 1 0 16.3 15.5A0.8 0.8 0 1 0 14.7 15.5",
    "down" to "M6 9L10.59 13.59Q12 15 13.41 13.59L18 9",
    "download" to "M12 3L12 15 M7 10L10.59 13.59Q12 15 13.41 13.59L17 10 M4 20L20 20",
    "edit" to "M6 20L6 20Q8 20 9.41 18.59L17.59 10.41Q19 9 17.59 7.59L16.41 6.41Q15 5 13.59 6.41L5.41 14.59Q4 16 4 18L4 18Q4 20 6 20Z M13.5 6.5L17.5 10.5",
    "emoji" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M9 10L9.01 10 M15 10L15.01 10 M8 15C10 17 14 17 16 15",
    "eye" to "M2 12S6 5 12 5S22 12 22 12S18 19 12 19S2 12 2 12Z M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12",
    "eyeOff" to "M3 3L21 21 M10.6 5.1A10 10 0 0 1 12 5C18 5 22 12 22 12A17 17 0 0 1 18.8 15.9 M6.6 6.6C3.9 8.4 2 12 2 12S6 19 12 19A9.6 9.6 0 0 0 16.4 17.9 M9.9 9.9A3 3 0 0 0 14.1 14.1",
    "fastForward" to "M14.6 7.2L19.4 10.8Q21 12 19.4 13.2L14.6 16.8Q13 18 13 16L13 8Q13 6 14.6 7.2Z M4.6 7.2L9.4 10.8Q11 12 9.4 13.2L4.6 16.8Q3 18 3 16L3 8Q3 6 4.6 7.2Z",
    "file" to "M8 3L12 3Q14 3 15.41 4.41L16.59 5.59Q18 7 18 9L18 19Q18 21 16 21L8 21Q6 21 6 19L6 5Q6 3 8 3Z M14 3L14 5Q14 7 16 7L18 7",
    "film" to "M6 4L18 4Q20 4 20 6L20 18Q20 20 18 20L6 20Q4 20 4 18L4 6Q4 4 6 4Z M8 4L8 20 M16 4L16 20 M4 8L8 8 M4 12L8 12 M4 16L8 16 M16 8L20 8 M16 12L20 12 M16 16L20 16",
    "filter" to "M6 5L18 5Q20 5 18.7 6.52L15.3 10.48Q14 12 14 14L14 16Q14 18 12.21 18.89L11.79 19.11Q10 20 10 18L10 14Q10 12 8.7 10.48L5.3 6.52Q4 5 6 5Z",
    "fit" to "M4 9L4 6Q4 4 6 4L9 4 M15 4L18 4Q20 4 20 6L20 9 M20 15L20 18Q20 20 18 20L15 20 M9 20L6 20Q4 20 4 18L4 15 M10 8L14 8Q16 8 16 10L16 14Q16 16 14 16L10 16Q8 16 8 14L8 10Q8 8 10 8Z",
    "flag" to "M5 21L5 4 M5 4L14 4Q16 4 15.11 5.79L14.89 6.21Q14 8 14.89 9.79L15.11 10.21Q16 12 14 12L5 12",
    "flame" to "M12 22A7 7 0 0 0 19 15C19 11 16 9 15 5C13.5 7 13 8.5 13 10C12 9 11 8 10.5 6C8 8.5 5 11 5 15A7 7 0 0 0 12 22Z",
    "folder" to "M5 6L7.59 6Q9 6 10 7L10 7Q11 8 12.41 8L19 8Q21 8 21 10L21 17Q21 19 19 19L5 19Q3 19 3 17L3 8Q3 6 5 6Z",
    "gamepad" to "M6 8L18 8A4 4 0 0 1 22 12L22 14A3 3 0 0 1 16.6 15.8L15.8 14.9Q15 14 13.8 14L10.2 14Q9 14 8.2 14.9L7.4 15.8A3 3 0 0 1 2 14L2 12A4 4 0 0 1 6 8Z M7 10L7 14 M5 12L9 12 M15.5 11L15.51 11 M17.5 13L17.51 13",
    "gauge" to "M3 17A9 9 0 0 1 21 17 M12 17L16 11 M3 17L21 17",
    "gear" to "M13 3.25L13.05 3.31Q14 4.5 15.5 4.25L15.5 4.25Q17 4 17.48 5.44L17.5 5.5Q18 7 19.23 7.99L19.27 8.01Q20.5 9 20 10.5L20 10.5Q19.5 12 20 13.5L20 13.5Q20.5 15 19.27 15.99L19.23 16.01Q18 17 17.5 18.5L17.48 18.56Q17 20 15.5 19.75L15.5 19.75Q14 19.5 13.05 20.69L13 20.75Q12 22 11 20.75L10.95 20.69Q10 19.5 8.5 19.75L8.5 19.75Q7 20 6.52 18.56L6.5 18.5Q6 17 4.77 16.01L4.73 15.99Q3.5 15 4 13.5L4 13.5Q4.5 12 4 10.5L4 10.5Q3.5 9 4.73 8.01L4.77 7.99Q6 7 6.5 5.5L6.52 5.44Q7 4 8.5 4.25L8.5 4.25Q10 4.5 10.95 3.31L11 3.25Q12 2 13 3.25Z M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12",
    "ghost" to "M5 19.48L5 10A7 7 0 0 1 19 10L19 19.48Q19 21 17.85 20L17.85 20Q16.7 19 15.55 20L15.55 20Q14.4 21 13.23 20.02L13.2 20Q12 19 10.8 20L10.77 20.02Q9.6 21 8.45 20L8.45 20Q7.3 19 6.15 20L6.15 20Q5 21 5 19.48Z M8.5 10.5A1 1 0 1 0 10.5 10.5A1 1 0 1 0 8.5 10.5 M13.5 10.5A1 1 0 1 0 15.5 10.5A1 1 0 1 0 13.5 10.5",
    "gift" to "M5 8L19 8Q21 8 21 10L21 10Q21 12 19 12L5 12Q3 12 3 10L3 10Q3 8 5 8Z M5 12L5 19Q5 21 7 21L17 21Q19 21 19 19L19 12 M12 8L12 21 M12 8C10.5 5 7 4 7 6.5S10 8 12 8Z M12 8C13.5 5 17 4 17 6.5S14 8 12 8Z",
    "globe" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M3 12L21 12 M12 3C15 6 15 18 12 21 M12 3C9 6 9 18 12 21",
    "grid" to "M6 4L9 4Q11 4 11 6L11 9Q11 11 9 11L6 11Q4 11 4 9L4 6Q4 4 6 4Z M15 4L18 4Q20 4 20 6L20 9Q20 11 18 11L15 11Q13 11 13 9L13 6Q13 4 15 4Z M6 13L9 13Q11 13 11 15L11 18Q11 20 9 20L6 20Q4 20 4 18L4 15Q4 13 6 13Z M15 13L18 13Q20 13 20 15L20 18Q20 20 18 20L15 20Q13 20 13 18L13 15Q13 13 15 13Z",
    "hand" to "M8 13L8 6A1.5 1.5 0 0 1 11 6L11 11 M11 11L11 4.5A1.5 1.5 0 0 1 14 4.5L14 11 M14 11L14 6A1.5 1.5 0 0 1 17 6L17 13 M17 12A1.5 1.5 0 0 1 20 12L20 14A7 7 0 0 1 13 21L12 21A7 7 0 0 1 6 17.6L4 14A1.5 1.5 0 0 1 6.6 12.5L8 14",
    "hash" to "M5 9L20 9 M4 15L19 15 M10 3L8 21 M16 3L14 21",
    "headphones" to "M4 18L4 13A8 8 0 0 1 20 13L20 18 M5.5 15L5.5 15Q7 15 7 16.5L7 18.5Q7 20 5.5 20L5.5 20Q4 20 4 18.5L4 16.5Q4 15 5.5 15Z M18.5 15L18.5 15Q20 15 20 16.5L20 18.5Q20 20 18.5 20L18.5 20Q17 20 17 18.5L17 16.5Q17 15 18.5 15Z",
    "heart" to "M12 20S4 15.3 4 9.5A4.5 4.5 0 0 1 12 7A4.5 4.5 0 0 1 20 9.5C20 15.3 12 20 12 20Z",
    "help" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M9.5 9.5A2.5 2.5 0 1 1 13 11.8C12.4 12.1 12 12.7 12 13.4L12 14 M12 17L12 17.5",
    "home" to "M3 11L10.42 5.23Q12 4 13.58 5.23L21 11 M5 9.5L5 18Q5 20 7 20L17 20Q19 20 19 18L19 9.5 M10 20L10 16Q10 14 12 14L12 14Q14 14 14 16L14 20",
    "hourglass" to "M6 3L18 3 M6 21L18 21 M7 3L7 4.5Q7 6 7.96 7.15L10.72 10.46Q12 12 10.72 13.54L7.96 16.85Q7 18 7 19.5L7 21 M17 3L17 4.5Q17 6 16.04 7.15L13.28 10.46Q12 12 13.28 13.54L16.04 16.85Q17 18 17 19.5L17 21",
    "image" to "M6 5L18 5Q20 5 20 7L20 17Q20 19 18 19L6 19Q4 19 4 17L4 7Q4 5 6 5Z M4 16L7.59 12.41Q9 11 10.41 12.41L12 14Q13 15 14 14L14 14Q15 13 16 14L20 18 M14 9A1.5 1.5 0 1 0 17 9A1.5 1.5 0 1 0 14 9",
    "info" to "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12 M12 11L12 17 M12 7.5L12 8",
    "joystick" to "M9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6 M12 9L12 15 M6 15L18 15Q20 15 20 17L20 18Q20 20 18 20L6 20Q4 20 4 18L4 17Q4 15 6 15Z",
    "keyboard" to "M4 6L20 6Q22 6 22 8L22 16Q22 18 20 18L4 18Q2 18 2 16L2 8Q2 6 4 6Z M6 10L7 10 M10 10L11 10 M14 10L15 10 M18 10L19 10 M7 14L17 14",
    "leave" to "M3 14C8 9 16 9 21 14L19.69 15.31Q18.5 16.5 17 15.75L16.62 15.56Q15.5 15 15.5 13.75L15.5 12.5C13.5 11.8 10.5 11.8 8.5 12.5L8.5 13.75Q8.5 15 7.38 15.56L7 15.75Q5.5 16.5 4.31 15.31Z",
    "left" to "M15 6L10.41 10.59Q9 12 10.41 13.41L15 18",
    "levels" to "M4 21L4 14 M4 10L4 3 M12 21L12 12 M12 8L12 3 M20 21L20 16 M20 12L20 3 M1 14L7 14 M9 8L15 8 M17 16L23 16",
    "lightbulb" to "M9 18L15 18 M10 21L14 21 M12 3A6 6 0 0 0 8.5 13.9C9.1 14.4 9.5 15.1 9.5 16L14.5 16C14.5 15.1 14.9 14.4 15.5 13.9A6 6 0 0 0 12 3Z",
    "link" to "M10 14A4 4 0 0 0 15.7 14L18.7 11A4 4 0 0 0 13 5.3L12 6.3 M14 10A4 4 0 0 0 8.3 10L5.3 13A4 4 0 0 0 11 18.7L12 17.7",
    "list" to "M9 6L20 6 M9 12L20 12 M9 18L20 18 M4 6L4.01 6 M4 12L4.01 12 M4 18L4.01 18",
    "lock" to "M8 11L16 11Q18 11 18 13L18 19Q18 21 16 21L8 21Q6 21 6 19L6 13Q6 11 8 11Z M8 11L8 7A4 4 0 0 1 16 7L16 11",
    "magnet" to "M8 3L8 3Q10 3 10 5L10 11A2 2 0 0 0 14 11L14 5Q14 3 16 3L16 3Q18 3 18 5L18 11A6 6 0 0 1 6 11L6 5Q6 3 8 3Z M6 7L10 7 M14 7L18 7",
    "mail" to "M5 5L19 5Q21 5 21 7L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Q3 5 5 5Z M3 6L10.42 11.77Q12 13 13.58 11.77L21 6",
    "map" to "M4.9 5.37L7.1 4.63Q9 4 10.9 4.63L13.1 5.37Q15 6 16.9 5.37L19.1 4.63Q21 4 21 6L21 16Q21 18 19.1 18.63L16.9 19.37Q15 20 13.1 19.37L10.9 18.63Q9 18 7.1 18.63L4.9 19.37Q3 20 3 18L3 8Q3 6 4.9 5.37Z M9 4L9 18 M15 6L15 20",
    "maximize" to "M4 9L4 6Q4 4 6 4L9 4 M15 4L18 4Q20 4 20 6L20 9 M20 15L20 18Q20 20 18 20L15 20 M9 20L6 20Q4 20 4 18L4 15",
    "medal" to "M6 15A6 6 0 1 0 18 15A6 6 0 1 0 6 15 M7 3L10 9.5 M17 3L14 9.5 M12 12.5L12 17.5",
    "mic" to "M12 3A3 3 0 0 0 9 6L9 12A3 3 0 0 0 15 12L15 6A3 3 0 0 0 12 3Z M5 11A7 7 0 0 0 19 11 M12 18L12 21",
    "micOff" to "M12 3A3 3 0 0 0 9 6L9 12A3 3 0 0 0 15 12L15 6A3 3 0 0 0 12 3Z M5 11A7 7 0 0 0 19 11 M12 18L12 21 M3 3L21 21",
    "minus" to "M5 12L19 12",
    "moon" to "M20 14.5A8 8 0 1 1 9.5 4A6.5 6.5 0 0 0 20 14.5Z",
    "move" to "M12 3L12 21 M3 12L21 12 M9 6L10.59 4.41Q12 3 13.41 4.41L15 6 M9 18L10.59 19.59Q12 21 13.41 19.59L15 18 M6 9L4.41 10.59Q3 12 4.41 13.41L6 15 M18 9L19.59 10.59Q21 12 19.59 13.41L18 15",
    "music" to "M9 18L9 7Q9 5 10.97 4.67L19.03 3.33Q21 3 21 5L21 16 M3 18A3 3 0 1 0 9 18A3 3 0 1 0 3 18 M15 16A3 3 0 1 0 21 16A3 3 0 1 0 15 16",
    "next" to "M9 6L13.59 10.59Q15 12 13.59 13.41L9 18",
    "note" to "M7 3L13 3Q15 3 16.41 4.41L17.59 5.59Q19 7 19 9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z M15 3L15 5Q15 7 17 7L19 7 M8 12L16 12 M8 16L14 16",
    "ornament" to "M6 15A6 6 0 1 0 18 15A6 6 0 1 0 6 15Z M11.5 6L12.5 6Q14 6 14 7.5L14 7.5Q14 9 12.5 9L11.5 9Q10 9 10 7.5L10 7.5Q10 6 11.5 6Z M12 3L12 6 M6.5 13Q12 16.5 17.5 13",
    "paste" to "M10.5 3L13.5 3Q15 3 15 4.5L15 4.5Q15 6 13.5 6L10.5 6Q9 6 9 4.5L9 4.5Q9 3 10.5 3Z M7 5L6 5Q5 5 5 6L5 19Q5 21 7 21L17 21Q19 21 19 19L19 6Q19 5 18 5L17 5",
    "pause" to "M8.5 4L8.5 4Q10 4 10 5.5L10 18.5Q10 20 8.5 20L8.5 20Q7 20 7 18.5L7 5.5Q7 4 8.5 4Z M15.5 4L15.5 4Q17 4 17 5.5L17 18.5Q17 20 15.5 20L15.5 20Q14 20 14 18.5L14 5.5Q14 4 15.5 4Z",
    "phoneCall" to "M5 3L7 3Q9 3 9.74 4.86L10.46 6.65Q11 8 9.75 8.75L8.5 9.5A11 11 0 0 0 14.5 15.5L15.25 14.25Q16 13 17.35 13.54L19.14 14.26Q21 15 21 17L21 19A2 2 0 0 1 19 21A16 16 0 0 1 3 5A2 2 0 0 1 5 3Z",
    "pin" to "M9 3L15 3 M10 3L10 7Q10 9 8.8 10.6L8.2 11.4Q7 13 9 13L15 13Q17 13 15.8 11.4L15.2 10.6Q14 9 14 7L14 3 M12 13L12 21",
    "play" to "M8.7 5.05L18.3 10.95Q20 12 18.3 13.05L8.7 18.95Q7 20 7 18L7 6Q7 4 8.7 5.05Z",
    "playlist" to "M3 6L15 6 M3 11L15 11 M3 16L10 16 M15 16L15 18Q15 20 16.71 18.97L18.29 18.03Q20 17 18.29 15.97L16.71 15.03Q15 14 15 16Z",
    "plus" to "M12 5L12 19 M5 12L19 12",
    "pointer" to "M6.79 3.89L17.21 9.11Q19 10 17.1 10.63L14.9 11.37Q13 12 12.37 13.9L11.63 16.1Q11 18 10.26 16.14L5.74 4.86Q5 3 6.79 3.89Z M13 12L18 17",
    "power" to "M12 3L12 12 M6.3 6.3A8 8 0 1 0 17.7 6.3",
    "present" to "M5 4L19 4Q21 4 21 6L21 14Q21 16 19 16L5 16Q3 16 3 14L3 6Q3 4 5 4Z M12 16L12 21 M9 21L15 21",
    "previous" to "M15 6L10.41 10.59Q9 12 10.41 13.41L15 18",
    "printer" to "M7 9L7 5Q7 3 9 3L15 3Q17 3 17 5L17 9 M7 17L5 17Q3 17 3 15L3 11A2 2 0 0 1 5 9L19 9A2 2 0 0 1 21 11L21 15Q21 17 19 17L17 17 M9 14L15 14Q17 14 17 16L17 19Q17 21 15 21L9 21Q7 21 7 19L7 16Q7 14 9 14Z",
    "puzzle" to "M6.75 8L8.5 8A2.5 2.5 0 1 1 13.5 8L15.25 8Q17 8 17 9.75L17 11.5A2.5 2.5 0 1 1 17 16.5L17 18.25Q17 20 15.25 20L13.5 20A2.5 2.5 0 1 0 8.5 20L6.75 20Q5 20 5 18.25L5 9.75Q5 8 6.75 8Z",
    "radio" to "M5 9L19 9Q21 9 21 11L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11Q3 9 5 9Z M7 9L17 4 M7 14.5A2 2 0 1 0 11 14.5A2 2 0 1 0 7 14.5 M15 13L18 13 M15 16.5L18 16.5",
    "record" to "M5 12A7 7 0 1 0 19 12A7 7 0 1 0 5 12 M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12",
    "redo" to "M15 14L18.59 10.41Q20 9 18.59 7.59L15 4 M20 9L9 9A5 5 0 0 0 9 19L12 19",
    "repeat" to "M4 12L4 9A3 3 0 0 1 7 6L19 6 M16 3L17.59 4.59Q19 6 17.59 7.41L16 9 M20 12L20 15A3 3 0 0 1 17 18L5 18 M8 21L6.41 19.41Q5 18 6.41 16.59L8 15",
    "rewind" to "M9.4 7.2L4.6 10.8Q3 12 4.6 13.2L9.4 16.8Q11 18 11 16L11 8Q11 6 9.4 7.2Z M19.4 7.2L14.6 10.8Q13 12 14.6 13.2L19.4 16.8Q21 18 21 16L21 8Q21 6 19.4 7.2Z",
    "right" to "M9 6L13.59 10.59Q15 12 13.59 13.41L9 18",
    "rocket" to "M12 3C15 5 17 8.5 17 13L16 14.5Q15 16 13.2 16L10.8 16Q9 16 8 14.5L7 13C7 8.5 9 5 12 3Z M10.5 10A1.5 1.5 0 1 0 13.5 10A1.5 1.5 0 1 0 10.5 10 M7 13L5.06 14.94Q4 16 4 17.5L4 17.5Q4 19 5.34 18.33L8 17 M17 13L18.94 14.94Q20 16 20 17.5L20 17.5Q20 19 18.66 18.33L16 17 M10 19L11 20.5Q12 22 13 20.5L14 19",
    "santaHat" to "M5 16L19 16Q21 16 21 18Q21 20 19 20L5 20Q3 20 3 18Q3 16 5 16Z M5 16C6 10 9 6 14 5C17 4.5 19.5 6.5 19.5 10.5 M17 16C16.5 13.5 16.5 11 17.5 9.5 M18 12A1.5 1.5 0 1 0 21 12A1.5 1.5 0 1 0 18 12",
    "save" to "M7 4L14 4Q16 4 17.41 5.41L17.59 5.59Q19 7 19 9L19 18Q19 20 17 20L7 20Q5 20 5 18L5 6Q5 4 7 4Z M8 4L8 7Q8 9 10 9L13 9Q15 9 15 7L15 4 M10 14L14 14Q16 14 16 16L16 18Q16 20 14 20L10 20Q8 20 8 18L8 16Q8 14 10 14Z",
    "scene" to "M5 5L19 5Q21 5 21 7L21 15Q21 17 19 17L5 17Q3 17 3 15L3 7Q3 5 5 5Z M8 21L16 21 M12 17L12 21",
    "scissors" to "M3 6A3 3 0 1 0 9 6A3 3 0 1 0 3 6 M3 18A3 3 0 1 0 9 18A3 3 0 1 0 3 18 M8.6 7.6L20 18 M8.6 16.4L20 6",
    "screens" to "M4 5L12 5Q14 5 14 7L14 12Q14 14 12 14L4 14Q2 14 2 12L2 7Q2 5 4 5Z M8 14L8 17 M5 17L11 17 M18 8L20 8Q22 8 22 10L22 15Q22 17 20 17L18 17Q16 17 16 15L16 10Q16 8 18 8Z",
    "screenshot" to "M4 8L4 6Q4 4 6 4L8 4 M16 4L18 4Q20 4 20 6L20 8 M20 16L20 18Q20 20 18 20L16 20 M8 20L6 20Q4 20 4 18L4 16 M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12",
    "search" to "M5 11A6 6 0 1 0 17 11A6 6 0 1 0 5 11 M15.5 15.5L20 20",
    "share" to "M4 12L4 17Q4 19 6 19L18 19Q20 19 20 17L20 12 M12 3L12 15 M7 8L10.59 4.41Q12 3 13.41 4.41L17 8",
    "shield" to "M13.87 3.7L18.13 5.3Q20 6 20 8L20 12C20 17 16.5 20 12 21C7.5 20 4 17 4 12L4 8Q4 6 5.87 5.3L10.13 3.7Q12 3 13.87 3.7Z",
    "shuffle" to "M3 7L5 7Q7 7 8.41 8.41L15.59 15.59Q17 17 19 17L21 17 M3 17L5 17Q7 17 8.41 15.59L15.59 8.41Q17 7 19 7L21 7 M18 4L19.59 5.59Q21 7 19.59 8.41L18 10 M18 14L19.59 15.59Q21 17 19.59 18.41L18 20",
    "sign" to "M6 5L18 5Q20 5 20 7L20 13Q20 15 18 15L6 15Q4 15 4 13L4 7Q4 5 6 5Z M8 15L6 21 M16 15L18 21 M8 9L16 9",
    "skipBack" to "M17.36 6.15L10.64 10.85Q9 12 10.64 13.15L17.36 17.85Q19 19 19 17L19 7Q19 5 17.36 6.15Z M5 5L5 19",
    "skipNext" to "M6.64 6.15L13.36 10.85Q15 12 13.36 13.15L6.64 17.85Q5 19 5 17L5 7Q5 5 6.64 6.15Z M19 5L19 19",
    "skull" to "M12 3A8 8 0 0 0 4 11C4 13.8 5.4 15.5 7 16.5L7 18.25Q7 20 8.75 20L15.25 20Q17 20 17 18.25L17 16.5C18.6 15.5 20 13.8 20 11A8 8 0 0 0 12 3Z M7.5 11.5A1.5 1.5 0 1 0 10.5 11.5A1.5 1.5 0 1 0 7.5 11.5 M13.5 11.5A1.5 1.5 0 1 0 16.5 11.5A1.5 1.5 0 1 0 13.5 11.5 M10.5 20L10.5 18 M13.5 20L13.5 18",
    "sliders" to "M4 6L13 6 M17 6L20 6 M13 4L13 8 M4 12L7 12 M11 12L20 12 M7 10L7 14 M4 18L15 18 M19 18L20 18 M15 16L15 20",
    "snapLeft" to "M5 5L19 5Q21 5 21 7L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Q3 5 5 5Z M12 5L12 19 M7.5 8L7.5 8Q9.5 8 9.5 10L9.5 14Q9.5 16 7.5 16L7.5 16Q5.5 16 5.5 14L5.5 10Q5.5 8 7.5 8Z",
    "snapRight" to "M5 5L19 5Q21 5 21 7L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Q3 5 5 5Z M12 5L12 19 M16.5 8L16.5 8Q18.5 8 18.5 10L18.5 14Q18.5 16 16.5 16L16.5 16Q14.5 16 14.5 14L14.5 10Q14.5 8 16.5 8Z",
    "snowflake" to "M2 12L22 12 M12 2L12 22 M20 16L17.41 13.41Q16 12 17.41 10.59L20 8 M4 8L6.59 10.59Q8 12 6.59 13.41L4 16 M16 4L13.41 6.59Q12 8 10.59 6.59L8 4 M8 20L10.59 17.41Q12 16 13.41 17.41L16 20",
    "sound" to "M6 9L6 9Q8 9 9.56 7.75L11.44 6.25Q13 5 13 7L13 17Q13 19 11.44 17.75L9.56 16.25Q8 15 6 15L6 15Q4 15 4 13L4 11Q4 9 6 9Z M16 9A4 4 0 0 1 16 15 M18.5 6.5A8 8 0 0 1 18.5 17.5",
    "soundOff" to "M6 9L6 9Q8 9 9.56 7.75L11.44 6.25Q13 5 13 7L13 17Q13 19 11.44 17.75L9.56 16.25Q8 15 6 15L6 15Q4 15 4 13L4 11Q4 9 6 9Z M16 9A4 4 0 0 1 16 15 M18.5 6.5A8 8 0 0 1 18.5 17.5 M3 3L21 21",
    "star" to "M12.86 4.81L13.94 7.09Q14.8 8.9 16.78 9.16L19.02 9.44Q21 9.7 19.54 11.07L17.86 12.63Q16.4 14 16.78 15.96L17.22 18.24Q17.6 20.2 15.84 19.26L13.76 18.14Q12 17.2 10.24 18.14L8.16 19.26Q6.4 20.2 6.78 18.24L7.22 15.96Q7.6 14 6.14 12.63L4.46 11.07Q3 9.7 4.98 9.44L7.22 9.16Q9.2 8.9 10.06 7.09L11.14 4.81Q12 3 12.86 4.81Z",
    "steps" to "M11.8 3.6L5.2 12.4Q4 14 6 14L9 14Q11 14 10.75 15.98L10.25 20.02Q10 22 11.2 20.4L17.8 11.6Q19 10 17 10L14 10Q12 10 12.25 8.02L12.75 3.98Q13 2 11.8 3.6Z",
    "stop" to "M9 7L15 7Q17 7 17 9L17 15Q17 17 15 17L9 17Q7 17 7 15L7 9Q7 7 9 7Z M12 2A10 10 0 1 0 12 22A10 10 0 1 0 12 2",
    "stream" to "M10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12 M7.8 7.8A6 6 0 0 0 7.8 16.2 M16.2 7.8A6 6 0 0 1 16.2 16.2 M4.9 4.9A10 10 0 0 0 4.9 19.1 M19.1 4.9A10 10 0 0 1 19.1 19.1",
    "streamOff" to "M10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12 M7.8 7.8A6 6 0 0 0 7.8 16.2 M16.2 7.8A6 6 0 0 1 16.2 16.2 M3 3L21 21",
    "studio" to "M4 6L9 6Q11 6 11 8L11 13Q11 15 9 15L4 15Q2 15 2 13L2 8Q2 6 4 6Z M15 6L20 6Q22 6 22 8L22 13Q22 15 20 15L15 15Q13 15 13 13L13 8Q13 6 15 6Z M7 19L17 19",
    "sun" to "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12 M12 2L12 4 M12 20L12 22 M2 12L4 12 M20 12L22 12 M4.9 4.9L6.3 6.3 M17.7 17.7L19.1 19.1 M4.9 19.1L6.3 17.7 M17.7 6.3L19.1 4.9",
    "switch" to "M7 7L20 7 M16 3L18.59 5.59Q20 7 18.59 8.41L16 11 M17 17L4 17 M8 13L5.41 15.59Q4 17 5.41 18.41L8 21",
    "sword" to "M20 6L20 6Q20 8 18.59 9.41L11.41 16.59Q10 18 8.59 16.59L7.41 15.41Q6 14 7.41 12.59L14.59 5.41Q16 4 18 4L18 4Q20 4 20 6Z M5 13L11 19 M7.5 16.5L4 20",
    "tab" to "M5 8L8.2 8Q10 8 11 6.5L11 6.5Q12 5 13.8 5L19 5Q21 5 21 7L21 17Q21 19 19 19L5 19Q3 19 3 17L3 10Q3 8 5 8Z",
    "tag" to "M5 3L9 3Q11 3 12.41 4.41L19.59 11.59Q21 13 19.59 14.41L14.41 19.59Q13 21 11.59 19.59L4.41 12.41Q3 11 3 9L3 5Q3 3 5 3Z M6.5 7.5A1 1 0 1 0 8.5 7.5A1 1 0 1 0 6.5 7.5",
    "terminal" to "M5 4L19 4Q21 4 21 6L21 18Q21 20 19 20L5 20Q3 20 3 18L3 6Q3 4 5 4Z M7 9L8.59 10.59Q10 12 8.59 13.41L7 15 M12 15L17 15",
    "text" to "M4 6L20 6 M12 6L12 19 M8 19L16 19",
    "thumbsDown" to "M7 12.5L7 5.5Q7 4 5.5 4L5.5 4Q4 4 4 5.5L4 12.5Q4 14 5.5 14L5.5 14Q7 14 7 12.5Z M7 14L11 21C12.5 21 13.5 20 13.5 18.5L13.5 16.75Q13.5 15 15.25 15L18.5 15A2 2 0 0 0 20.5 12.7L19.3 5.7A2 2 0 0 0 17.3 4L7 4",
    "thumbsUp" to "M7 11.5L7 18.5Q7 20 5.5 20L5.5 20Q4 20 4 18.5L4 11.5Q4 10 5.5 10L5.5 10Q7 10 7 11.5Z M7 10L11 3C12.5 3 13.5 4 13.5 5.5L13.5 7.25Q13.5 9 15.25 9L18.5 9A2 2 0 0 1 20.5 11.3L19.3 18.3A2 2 0 0 1 17.3 20L7 20",
    "transform" to "M8 6L16 6Q18 6 18 8L18 16Q18 18 16 18L8 18Q6 18 6 16L6 8Q6 6 8 6Z M5 3L5 3Q7 3 7 5L7 5Q7 7 5 7L5 7Q3 7 3 5L3 5Q3 3 5 3Z M19 3L19 3Q21 3 21 5L21 5Q21 7 19 7L19 7Q17 7 17 5L17 5Q17 3 19 3Z M5 17L5 17Q7 17 7 19L7 19Q7 21 5 21L5 21Q3 21 3 19L3 19Q3 17 5 17Z M19 17L19 17Q21 17 21 19L21 19Q21 21 19 21L19 21Q17 21 17 19L17 19Q17 17 19 17Z",
    "trash" to "M4 7L20 7 M10 11L10 17 M14 11L14 17 M6 7L7 19A2 2 0 0 0 9 21L15 21A2 2 0 0 0 17 19L18 7 M9 7L9 5.5Q9 4 10.5 4L13.5 4Q15 4 15 5.5L15 7",
    "tree" to "M13.28 4.54L16.2 8.04Q17 9 15.75 9L15.75 9Q14.5 9 15.28 9.98L17.56 12.83Q18.5 14 17 14L17 14Q15.5 14 16.5 15.11L18.66 17.51Q20 19 18 19L6 19Q4 19 5.34 17.51L7.5 15.11Q8.5 14 7 14L7 14Q5.5 14 6.44 12.83L8.72 9.98Q9.5 9 8.25 9L8.25 9Q7 9 7.8 8.04L10.72 4.54Q12 3 13.28 4.54Z M12 19L12 22",
    "trophy" to "M10 4L14 4Q16 4 16 6L16 9A4 4 0 0 1 8 9L8 6Q8 4 10 4Z M8 6L5 6A3 3 0 0 0 8.5 10 M16 6L19 6A3 3 0 0 1 15.5 10 M12 13L12 17 M8 20L16 20 M11.5 17L12.5 17Q14 17 14 18.5L14 18.5Q14 20 12.5 20L11.5 20Q10 20 10 18.5L10 18.5Q10 17 11.5 17Z",
    "undo" to "M9 14L5.41 10.41Q4 9 5.41 7.59L9 4 M4 9L15 9A5 5 0 0 1 15 19L12 19",
    "upload" to "M12 16L12 4 M7 9L10.59 5.41Q12 4 13.41 5.41L17 9 M4 20L20 20",
    "user" to "M8 8A4 4 0 1 0 16 8A4 4 0 1 0 8 8 M4 21A8 8 0 0 1 20 21",
    "users" to "M5 8A3.5 3.5 0 1 0 12 8A3.5 3.5 0 1 0 5 8 M2 20A6.5 6.5 0 0 1 15 20 M15 4.5A3.5 3.5 0 0 1 15 11.5 M17 14A6.5 6.5 0 0 1 22 20",
    "vertical" to "M8 2L16 2A1 1 0 0 1 17 3L17 21A1 1 0 0 1 16 22L8 22A1 1 0 0 1 7 21L7 3A1 1 0 0 1 8 2Z M10 6L14 6 M10 18L14 18",
    "volumeDown" to "M6 9L6 9Q8 9 9.56 7.75L11.44 6.25Q13 5 13 7L13 17Q13 19 11.44 17.75L9.56 16.25Q8 15 6 15L6 15Q4 15 4 13L4 11Q4 9 6 9Z M15 12L20 12",
    "volumeUp" to "M6 9L6 9Q8 9 9.56 7.75L11.44 6.25Q13 5 13 7L13 17Q13 19 11.44 17.75L9.56 16.25Q8 15 6 15L6 15Q4 15 4 13L4 11Q4 9 6 9Z M17 9L17 15 M14 12L20 12",
    "wifi" to "M2 9A15 15 0 0 1 22 9 M5 12.5A10 10 0 0 1 19 12.5 M8.5 16A5 5 0 0 1 15.5 16 M11 19.5A1 1 0 1 0 13 19.5A1 1 0 1 0 11 19.5",
    "window" to "M5 5L19 5Q21 5 21 7L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Q3 5 5 5Z M3 9L21 9",
    "zoomIn" to "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5 M15.5 15.5L21 21 M10.5 7.5L10.5 13.5 M7.5 10.5L13.5 10.5",
    "zoomOut" to "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5 M15.5 15.5L21 21 M7.5 10.5L13.5 10.5",
)

/** The path of the icon with this name, or the plain app icon when there is none. */
fun iconPath(name: String): String = ICONS[name] ?: ICONS.getValue("app")

/** A key colour's look, the same as the PC's (brand.md). Never red or green: those mean live and on. */
fun keyColour(name: String): Color? = keyColourOnDark(name)?.let {
    // On Light, the same hue darkened until it reads on a key (4.5 to 1 is the floor; 7 is aimed for)
    if (Midnight.day) Midnight.readableOn(it, Midnight.surface2) else it
}

private fun keyColourOnDark(name: String): Color? = when (name) {
    "purple" -> Color(0xFFB49CFF)
    "indigo" -> Color(0xFF7FAEFF)
    "teal" -> Color(0xFF4FD8C8)
    "orange" -> Color(0xFFFFA266)
    "pink" -> Color(0xFFFF8FCF)
    "sand" -> Color(0xFFE0C48F)
    else -> null
}

/**
 * The person's own picture from the PC (plan 5.3), round; with none, the first letter of
 * their name in their colour; with no name, nothing. Decoration only: the deck's name
 * beside it says what it is.
 */
@Composable
fun MeAvatar(deck: dev.projectcontrol.deck.model.Deck, size: Dp) {
    val picture = deck.mePicture.takeIf { it.isNotEmpty() }?.let { KeyPictures.of(it) }
    val circle = androidx.compose.foundation.shape.CircleShape
    if (picture != null) {
        PictureView(picture, Modifier.size(size).clip(circle), crop = true)
        return
    }
    val initial = deck.meName.trim().firstOrNull()?.uppercase() ?: return
    val colour = keyColourOnDark(deck.meColor) // the light tone on both looks: its letter is dark
    androidx.compose.foundation.layout.Box(
        Modifier.size(size).clip(circle).background(colour ?: Midnight.surface3),
        contentAlignment = androidx.compose.ui.Alignment.Center,
    ) {
        androidx.compose.foundation.text.BasicText(
            initial,
            style = androidx.compose.ui.text.TextStyle(
                color = if (colour != null) Color(0xFF0A0912) else Midnight.text,
                // A part of the circle, so the largest text size never pushes the letter out of it
                fontSize = with(androidx.compose.ui.platform.LocalDensity.current) { (size * 0.45f).toSp() },
                fontWeight = androidx.compose.ui.text.font.FontWeight.SemiBold,
            ),
        )
    }
}

/** One outline icon. Decoration only: the key's words name it. */
@Composable
fun Icon(name: String, color: Color, size: Dp = 22.dp, modifier: Modifier = Modifier) {
    // A key's own picture, once the PC has sent it
    val picture = KeyPictures.of(name)
    if (picture != null) {
        PictureView(picture, modifier.size(size + 6.dp).clip(androidx.compose.foundation.shape.RoundedCornerShape(6.dp)))
        return
    }
    val path = remember(name) { PathParser().parsePathString(iconPath(name)).toPath() }
    Canvas(modifier.size(size)) {
        val unit = this.size.minDimension / 24f
        scale(unit, unit, pivot = androidx.compose.ui.geometry.Offset.Zero) {
            drawPath(path, color, style = Stroke(width = 1.8f, cap = StrokeCap.Round, join = StrokeJoin.Round))
            // Record is a filled dot in its ring (plan 5.21), as every recorder shows it
            if (name == "record") drawCircle(color, radius = 3.9f, center = androidx.compose.ui.geometry.Offset(12f, 12f))
        }
    }
}

/**
 * A key's own picture, fitted (or filling, [crop]) and centred. A GIF plays its frames in
 * turn while it's on screen (plan 9.16), and holds its first frame on Saver. Decoration only.
 */
@Composable
fun PictureView(picture: KeyPicture, modifier: Modifier, crop: Boolean = false) {
    var elapsed by remember(picture) { mutableLongStateOf(0L) }
    // On Saver, low battery or Reduce motion a GIF shows its first frame (final design)
    val moving = LocalEffects.current
    if (!moving) elapsed = 0L
    if (picture.frames > 1 && moving) {
        LaunchedEffect(picture) {
            val start = withFrameMillis { it }
            while (true) {
                kotlinx.coroutines.delay(picture.ms.toLong())
                elapsed = withFrameMillis { it } - start
            }
        }
    }
    val frame = picture.frameAt(elapsed)
    Canvas(modifier) {
        val sw = picture.strip.width.toFloat()
        val sh = picture.frameHeight.toFloat()
        val scale = if (crop) maxOf(size.width / sw, size.height / sh) else minOf(size.width / sw, size.height / sh)
        val w = sw * scale
        val h = sh * scale
        drawImage(
            picture.strip,
            srcOffset = androidx.compose.ui.unit.IntOffset(0, frame * picture.frameHeight),
            srcSize = androidx.compose.ui.unit.IntSize(picture.strip.width, picture.frameHeight),
            dstOffset = androidx.compose.ui.unit.IntOffset(((size.width - w) / 2).toInt(), ((size.height - h) / 2).toInt()),
            dstSize = androidx.compose.ui.unit.IntSize(w.toInt(), h.toInt()),
        )
    }
}
