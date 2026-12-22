// Lost the PC (final design, "Lost the PC"): the deck stays where it was, dimmed and not
// pressable, under a banner that says what happened and tries again; Panic's place says it
// can't reach the PC and names the PC's own Ctrl+Alt+P, which works without the phone.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.Deck

/** How many of the deck's keys show, dimmed, behind the banner. */
const val LOST_KEYS = 12

/** The dimmed keys: the first page's first [LOST_KEYS], three to a row. */
fun lostKeys(deck: Deck): List<List<String>> =
    deck.pages.firstOrNull()?.keys.orEmpty().take(LOST_KEYS).map { it.label }.chunked(3)

@Composable
fun LostPc(deck: Deck, why: String, onTryAgain: () -> Unit, onPairAgain: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(Space.x4),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        // The banner: what happened, the likely reason, and a way back
        Column(
            Modifier.fillMaxWidth().background(Midnight.surface2, Shapes.m).border(1.dp, Midnight.warnText, Shapes.m).padding(Space.x4)
                .semantics { liveRegion = LiveRegionMode.Polite },
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            BasicText(t("Can't reach the PC"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.warnText, fontSize = Type.subtitle, fontWeight = FontWeight.Bold))
            BasicText(t("Your PC may be asleep, or off this Wi-Fi.") + if (why.isNotBlank()) " " + why else "", style = TextRole.bodyL)
            BasicText(t("Trying again every 3 seconds."), style = TextRole.muted)
            Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Box(Modifier.weight(1f)) { Button("Try again", Midnight.accent, Midnight.onAccent, onTryAgain) }
                Box(Modifier.weight(1f)) { Button("Pair again", Midnight.surface3, Midnight.text, onPairAgain) }
            }
        }
        // The deck, dimmed: seen, never pressed, and quiet for TalkBack
        Column(
            Modifier.weight(1f).alpha(0.35f).clearAndSetSemantics { },
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            lostKeys(deck).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    row.forEach { label ->
                        Box(Modifier.weight(1f).aspectRatio(1f).background(Midnight.surface1, Shapes.m), contentAlignment = Alignment.Center) {
                            BasicText(label, maxLines = 2, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.caption, textAlign = TextAlign.Center), modifier = Modifier.padding(Space.x1))
                        }
                    }
                    repeat(3 - row.size) { Box(Modifier.weight(1f)) }
                }
            }
        }
        // Panic's place: it can't reach the PC from here, so it says what can
        Column(
            Modifier.fillMaxWidth().heightIn(min = 64.dp).border(2.dp, Midnight.panic, Shapes.m).padding(Space.x3),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            BasicText(t("Panic can't reach the PC"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.bodyL, fontWeight = FontWeight.Bold))
            BasicText(t("On the PC, Ctrl+Alt+P runs Panic too."), style = TextRole.muted)
        }
    }
}
