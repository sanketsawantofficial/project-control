// Before the phone is paired, or while it reaches its PC: one clear step at a time.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * `title` and `words` say where things stand; `action` is the one button (or none),
 * `second` a quieter one (Pair again, say).
 */
@Composable
fun PairScreen(
    name: String,
    title: String,
    words: String,
    action: String?,
    onAction: () -> Unit,
    second: String? = null,
    onSecond: () -> Unit = {},
    third: String? = null,
    onThird: () -> Unit = {},
    icon: String = "mark",
    /** A quiet link under the words: "No Wi-Fi? Use a USB cable" (plan 6.91). */
    link: String? = null,
    onLink: () -> Unit = {},
    /** Numbered things to check (plan 5.22), "{app}" standing for `name`. */
    checks: List<String> = emptyList(),
    /** Something is under way (looking for the PC): a line moves under the words. */
    busy: Boolean = false,
    /** Where this is in the first set-up: "Step 3 of 3: pair with your PC". */
    step: String? = null,
) {
    val picture: @Composable (Dp) -> Unit = { size ->
        if (icon == "mark") {
            FestiveMark(size)
        } else {
            Box(Modifier.size(size).background(Midnight.surface2, Shapes.l), contentAlignment = Alignment.Center) { Icon(icon, Midnight.link, size = size / 2) }
        }
    }
    val cable: @Composable () -> Unit = {
        if (link != null) {
            BasicText(
                t(link),
                modifier = Modifier.heightIn(min = 44.dp).clickable(role = Role.Button, onClick = onLink).padding(vertical = Space.x2),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.link, fontSize = Type.body, fontWeight = FontWeight.Medium),
            )
        }
    }
    FestiveBackdrop {
        WordsAndButtons(
            Modifier.safeDrawingPadding().padding(Space.x6),
            buttons = { side ->
                if (step != null) BasicText(t(step), style = TextRole.caption)
                if (action != null) Button(action, Midnight.accent, Midnight.onAccent, onAction)
                if (second != null) Button(second, Midnight.surface2, Midnight.text, onSecond)
                if (third != null) Button(third, Color.Transparent, Midnight.text2, onThird)
                // On its side the cable's link joins the buttons, so the words fit beside them
                if (side) cable()
            },
        ) { side ->
            BasicText(name, style = TextRole.muted)
            val heading = TextRole.pageTitle.copy(lineHeight = 34.sp)
            if (side) {
                // The picture beside the title: the height goes to the words
                Row(Modifier.padding(top = Space.x3), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x4)) {
                    picture(48.dp)
                    BasicText(t(title), Modifier.semantics { heading() }, style = heading)
                }
            } else {
                Box(Modifier.padding(top = Space.x7)) { picture(64.dp) }
                BasicText(t(title), modifier = Modifier.padding(top = Space.x6).semantics { heading() }, style = heading)
            }
            BasicText(
                // No empty lines on its side, where the height is short
                t(words).let { if (side) it.replace("\n\n", "\n") else it },
                modifier = Modifier.padding(top = Space.x3),
                style = TextRole.mutedL.copy(lineHeight = 24.sp),
            )
            if (busy) BusyLine(Modifier.padding(top = Space.x5))
            if (checks.isNotEmpty()) {
                BasicText(t("Check these:"), modifier = Modifier.padding(top = if (side) Space.x3 else Space.x5), style = TextRole.label)
                checks.forEachIndexed { at, check ->
                    Row(Modifier.padding(top = Space.x2), horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                        BasicText("${at + 1}.", style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold))
                        BasicText(t(check).replace("{app}", name), style = TextRole.bodyL)
                    }
                }
            }
            if (!side) Box(Modifier.padding(top = Space.x2)) { cable() }
        }
    }
}

/** The camera is off for this app: how to allow it, and pairing without it (hand test, 23 Dec). */
@Composable
fun CameraOffScreen(name: String, onAllow: () -> Unit, onWithout: () -> Unit, onCancel: () -> Unit) = PairScreen(
    name, "The camera is off for this app",
    "The QR code needs the camera. Tap Allow the camera. If the phone's settings open, pick Permissions, then Camera.",
    "Allow the camera", onAllow, "Pair without the camera", onWithout, "Cancel", onCancel, icon = "studio",
)

/** A line with a lit part running along it while the phone is at work. With Light effects or
 *  reduced motion it's a still line; the title says what is under way either way. */
@Composable
internal fun BusyLine(modifier: Modifier = Modifier) {
    val moving = LocalEffects.current
    var now by remember { mutableLongStateOf(0L) }
    if (moving) {
        LaunchedEffect(Unit) {
            val start = withFrameMillis { it }
            while (true) withFrameMillis { now = it - start }
        }
    }
    Canvas(modifier.fillMaxWidth().height(4.dp).clip(Shapes.s).background(Midnight.surface3).clearAndSetSemantics { }) {
        val part = size.width / 3
        val at = if (moving) (now % BUSY_MS) / BUSY_MS.toFloat() * (size.width + part) - part else 0f
        drawRoundRect(Midnight.accent, topLeft = Offset(at, 0f), size = Size(part, size.height), cornerRadius = CornerRadius(size.height / 2))
    }
}

private const val BUSY_MS = 1_400L

@Composable
internal fun Button(words: String, back: Color, front: Color, onClick: () -> Unit) = Button(words, back, front, null, onClick)

/** `says`: for a screen reader, when the words alone don't say of what ("Bring back"). */
@Composable
internal fun Button(words: String, back: Color, front: Color, says: String?, onClick: () -> Unit) {
    Box(
        Modifier
            .fillMaxWidth()
            .heightIn(min = Final.buttonMain)
            .background(back, Shapes.m)
            .clickable(role = Role.Button, onClick = onClick)
            .then(if (says != null) Modifier.saysOnly(says) else Modifier),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(t(words), style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.subtitle, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center))
    }
}

/** A short list to pick one from (which PC is yours), each a full-width button. */
@Composable
fun ChoiceScreen(name: String, title: String, options: List<String>, onPick: (Int) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(horizontal = Space.x6)) {
        // Two to a row on its side; a long list scrolls either way
        val across = if (onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())) 2 else 1
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(vertical = Space.x6),
            verticalArrangement = Arrangement.spacedBy(Space.x3),
        ) {
            BasicText(name, style = TextRole.mutedL)
            BasicText(t(title), style = TextRole.pageTitle)
            options.withIndex().chunked(across).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                    row.forEach { (index, option) ->
                        Box(Modifier.weight(1f)) { Button(option, Midnight.surface2, Midnight.text) { onPick(index) } }
                    }
                    repeat(across - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/** What to check when the phone can't reach its PC (plan 5.22), the most common first. */
val NOT_CONNECTED_CHECKS = listOf(
    "Your phone and PC are on the same Wi-Fi",
    "{app} is open on the PC",
    "Windows calls this Wi-Fi Private: on the PC, Settings, Network, your Wi-Fi, Private network",
)

/** The way round Wi-Fi: the phone's cable (plan 6.91). */
const val CABLE_LINK = "No Wi-Fi? Use a USB cable: turn on USB tethering"
