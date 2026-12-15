// The phone's first screen, once (plan 6.73): what it is and three promises, then pairing.
// One screen, not a deck of cards (Nielsen Norman Group: up-front tours are skipped and
// forgotten); choices stay on the PC, and the three tour cards come after pairing.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The three promises: an icon and one line each. */
val WELCOME = listOf(
    "wifi" to "Works over your home Wi-Fi. No account.",
    "lock" to "What you say, show or type never leaves your PC and phone.",
    "shield" to "Panic and Mic Guard are free, always.",
)

@Composable
fun WelcomeScreen(name: String, onStart: () -> Unit, onSample: () -> Unit) {
    FestiveBackdrop { Column(Modifier.fillMaxSize().safeDrawingPadding().padding(Space.x6)) {
        BasicText(name, style = TextRole.muted)
        Box(Modifier.padding(top = Space.x7)) { FestiveMark(64.dp) }
        if (Season.on) BasicText(t(GREETING), modifier = Modifier.padding(top = Space.x4), style = TextRole.label)
        BasicText(
            t("Your phone, a control deck for your PC"),
            modifier = Modifier.padding(top = Space.x6),
            style = TextRole.pageTitle.copy(lineHeight = 34.sp),
        )
        Column(Modifier.padding(top = Space.x6), verticalArrangement = Arrangement.spacedBy(Space.x4)) {
            WELCOME.forEach { (icon, words) ->
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                    Box(Modifier.size(40.dp).background(Midnight.surface2, Shapes.s), contentAlignment = Alignment.Center) {
                        Icon(icon, Midnight.link, size = 20.dp)
                    }
                    BasicText(t(words), modifier = Modifier.weight(1f), style = TextRole.mutedL)
                }
            }
        }
        Spacer(Modifier.weight(1f))
        BasicText(t("Step 1 of 2: next, pair with your PC"), modifier = Modifier.padding(bottom = Space.x3), style = TextRole.caption)
        Column(verticalArrangement = Arrangement.spacedBy(Space.x3)) {
            Button("Get started", Midnight.accent, Midnight.onAccent, onStart)
            Button("See a sample deck first", Color.Transparent, Midnight.text2, onSample)
        }
    } }
}
