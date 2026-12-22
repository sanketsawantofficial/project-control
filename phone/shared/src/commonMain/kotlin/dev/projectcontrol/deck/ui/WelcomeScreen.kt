// The phone's first screen, once (plan 6.73): what it is and three promises, then pairing.
// One screen, not a deck of cards (Nielsen Norman Group: up-front tours are skipped and
// forgotten); choices stay on the PC, and the three tour cards come after pairing.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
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
    FestiveBackdrop {
        WordsAndButtons(
            Modifier.safeDrawingPadding().padding(Space.x6),
            buttons = {
                BasicText(t("Step 1 of 3: next, set it up for your hand"), style = TextRole.caption)
                Button("Get started", Midnight.accent, Midnight.onAccent, onStart)
                Button("See a sample deck first", Color.Transparent, Midnight.text2, onSample)
            },
        ) { side ->
            val title = TextRole.pageTitle.copy(lineHeight = 34.sp)
            BasicText(name, style = TextRole.muted)
            if (side) {
                if (Season.on) BasicText(t(GREETING), modifier = Modifier.padding(top = Space.x1), style = TextRole.label)
                Row(Modifier.padding(top = Space.x3), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x4)) {
                    FestiveMark(48.dp)
                    BasicText(t("Your phone, a control deck for your PC"), style = title)
                }
            } else {
                Box(Modifier.padding(top = Space.x7)) { FestiveMark(64.dp) }
                if (Season.on) BasicText(t(GREETING), modifier = Modifier.padding(top = Space.x4), style = TextRole.label)
                BasicText(t("Your phone, a control deck for your PC"), modifier = Modifier.padding(top = Space.x6), style = title)
            }
            Column(Modifier.padding(top = if (side) Space.x4 else Space.x6), verticalArrangement = Arrangement.spacedBy(if (side) Space.x2 else Space.x4)) {
                WELCOME.forEach { (icon, words) ->
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                        Box(Modifier.size(40.dp).background(Midnight.surface2, Shapes.s), contentAlignment = Alignment.Center) {
                            Icon(icon, Midnight.link, size = 20.dp)
                        }
                        BasicText(t(words), modifier = Modifier.weight(1f), style = TextRole.mutedL)
                    }
                }
            }
        }
    }
}

/** Your hand (final design, "Phone onboarding 2"): what Skip leaves, right hand and medium keys. */
val HAND_SKIPPED = false to KeySize.Medium

/**
 * Set the phone up for the hand that holds it, before pairing (final design): Left or
 * Right hand puts Panic and the mic where the thumb rests; key size, buzz when a tap
 * works, and when the screen stays on. Each changes at once; Settings keeps them.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun HandScreen(
    panicLeft: Boolean,
    onPanicLeft: (Boolean) -> Unit,
    keySize: KeySize,
    onKeySize: (KeySize) -> Unit,
    buzz: Boolean,
    onBuzz: (Boolean) -> Unit,
    screenOn: ScreenOn,
    onScreenOn: (ScreenOn) -> Unit,
    onContinue: () -> Unit,
    onSkip: () -> Unit,
) {
    val buzzing: @Composable () -> Unit = { SwitchRow("Buzz when a tap works", buzz, onChange = onBuzz) }
    WordsAndButtons(
        Modifier.background(Midnight.bg).safeDrawingPadding().padding(Space.x6),
        buttons = { side ->
            // On its side the switch joins the buttons, where there's room
            Column {
                if (side) buzzing()
                BasicText(t("Step 2 of 3: next, pair with your PC"), style = TextRole.caption)
            }
            Button("Continue", Midnight.accent, Midnight.onAccent, onContinue)
            Button("Skip", Color.Transparent, Midnight.text2, onSkip)
        },
    ) { side ->
        BasicText(t("Set it up for your hand"), style = TextRole.pageTitle.copy(lineHeight = 34.sp))
        BasicText(t("Panic and the mic go where your thumb rests. You can change all of this later in Settings."), modifier = Modifier.padding(top = Space.x3), style = TextRole.mutedL)
        BasicText(t("Which hand holds the phone?"), modifier = Modifier.padding(top = if (side) Space.x4 else Space.x6, bottom = Space.x2), style = TextRole.label)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            Chip("Left hand", panicLeft, ticked = true) { onPanicLeft(true) }
            Chip("Right hand", !panicLeft, ticked = true) { onPanicLeft(false) }
        }
        BasicText(t("Key size"), modifier = Modifier.padding(top = if (side) Space.x4 else Space.x5, bottom = Space.x2), style = TextRole.label)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            listOf(KeySize.Large, KeySize.Medium, KeySize.Small).forEach { size -> Chip(size.words, size == keySize, ticked = true) { onKeySize(size) } }
        }
        // What is really set, not a switch that looks off while the screen stays on
        BasicText(t("Keep the screen on"), modifier = Modifier.padding(top = if (side) Space.x4 else Space.x5, bottom = Space.x2), style = TextRole.label)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            ScreenOn.entries.forEach { each -> Chip(each.words, each == screenOn, ticked = true) { onScreenOn(each) } }
        }
        if (!side) Box(Modifier.padding(top = Space.x4)) { buzzing() }
    }
}
