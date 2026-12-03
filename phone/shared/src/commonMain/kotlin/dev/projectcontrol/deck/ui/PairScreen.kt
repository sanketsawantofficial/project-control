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
import androidx.compose.foundation.shape.RoundedCornerShape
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
) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        BasicText(name, style = TextStyle(color = Midnight.text2, fontSize = 15.sp))
        BasicText(t(title), style = TextStyle(color = Midnight.text, fontSize = 26.sp, fontWeight = FontWeight.SemiBold))
        BasicText(t(words), style = TextStyle(color = Midnight.text2, fontSize = 16.sp, lineHeight = 24.sp))
        if (action != null) Button(action, Midnight.accent, Color.White, onAction)
        if (second != null) Button(second, Midnight.surface2, Midnight.text, onSecond)
    }
}

@Composable
private fun Button(words: String, back: Color, front: Color, onClick: () -> Unit) {
    Box(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(back, RoundedCornerShape(14.dp))
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(t(words), style = TextStyle(color = front, fontSize = 17.sp, fontWeight = FontWeight.SemiBold))
    }
}

/** A short list to pick one from (which PC is yours), each a full-width button. */
@Composable
fun ChoiceScreen(name: String, title: String, options: List<String>, onPick: (Int) -> Unit) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText(name, style = TextStyle(color = Midnight.text2, fontSize = 15.sp))
        BasicText(t(title), style = TextStyle(color = Midnight.text, fontSize = 26.sp, fontWeight = FontWeight.SemiBold))
        options.forEachIndexed { index, option -> Button(option, Midnight.surface2, Midnight.text) { onPick(index) } }
    }
}

/**
 * The check before going live: each problem in words with its one-tap fix, then Go live
 * anyway or Not now. Going live with a problem is the person's call, never blocked.
 */
@Composable
fun CheckScreen(
    name: String,
    problems: List<Pair<String, String?>>,
    onFix: (Int) -> Unit,
    onGoAnyway: () -> Unit,
    onCancel: () -> Unit,
) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText(name, style = TextStyle(color = Midnight.text2, fontSize = 15.sp))
        BasicText(t("Before you go live"), style = TextStyle(color = Midnight.text, fontSize = 26.sp, fontWeight = FontWeight.SemiBold))
        problems.forEachIndexed { index, (words, fixWords) ->
            BasicText(t(words), style = TextStyle(color = Midnight.liveText, fontSize = 16.sp, lineHeight = 22.sp))
            if (fixWords != null) Button(fixWords, Midnight.surface2, Midnight.text) { onFix(index) }
        }
        Button("Go live anyway", Midnight.live, Color.White, onGoAnyway)
        Button("Not now", Midnight.surface2, Midnight.text, onCancel)
    }
}
