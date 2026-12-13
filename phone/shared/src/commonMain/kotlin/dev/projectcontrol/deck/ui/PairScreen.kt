// Before the phone is paired, or while it reaches its PC: one clear step at a time.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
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
) {
    Column(Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(Space.x6)) {
        BasicText(name, style = TextRole.muted)
        if (icon == "mark") {
            Box(Modifier.padding(top = Space.x7)) { Mark(64.dp) }
        } else {
            Box(
                Modifier.padding(top = Space.x7).size(64.dp).background(Midnight.surface2, Shapes.l),
                contentAlignment = Alignment.Center,
            ) { Icon(icon, Midnight.link, size = 32.dp) }
        }
        BasicText(
            t(title),
            modifier = Modifier.padding(top = Space.x6),
            style = TextRole.pageTitle.copy(lineHeight = 34.sp),
        )
        BasicText(
            t(words),
            modifier = Modifier.padding(top = Space.x3),
            style = TextRole.mutedL.copy(lineHeight = 24.sp),
        )
        if (link != null) {
            BasicText(
                t(link),
                modifier = Modifier.padding(top = Space.x2).heightIn(min = 44.dp).clickable(role = Role.Button, onClick = onLink).padding(vertical = Space.x2),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.link, fontSize = Type.body, fontWeight = FontWeight.Medium),
            )
        }
        Spacer(Modifier.weight(1f))
        Column(verticalArrangement = Arrangement.spacedBy(Space.x3)) {
            if (action != null) Button(action, Midnight.accent, Midnight.onAccent, onAction)
            if (second != null) Button(second, Midnight.surface2, Midnight.text, onSecond)
            if (third != null) Button(third, Color.Transparent, Midnight.text2, onThird)
        }
    }
}

@Composable
internal fun Button(words: String, back: Color, front: Color, onClick: () -> Unit) {
    Box(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(back, Shapes.m)
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(t(words), style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.subtitle, fontWeight = FontWeight.SemiBold))
    }
}

/** A short list to pick one from (which PC is yours), each a full-width button. */
@Composable
fun ChoiceScreen(name: String, title: String, options: List<String>, onPick: (Int) -> Unit) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(Space.x6),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        BasicText(name, style = TextRole.mutedL)
        BasicText(t(title), style = TextRole.pageTitle)
        options.forEachIndexed { index, option -> Button(option, Midnight.surface2, Midnight.text) { onPick(index) } }
    }
}
