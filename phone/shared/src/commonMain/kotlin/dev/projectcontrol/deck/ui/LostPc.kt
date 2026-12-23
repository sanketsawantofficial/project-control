// Lost the PC (final design, "Lost the PC"): the deck stays where it was, dimmed and not
// pressable, under a banner that says what happened and tries again; Panic's place says it
// can't reach the PC and names the PC's own Ctrl+Alt+P, which works without the phone.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.link.LOST_THE_PC
import dev.projectcontrol.deck.model.Deck

/** How many of the deck's keys show, dimmed, behind the banner. */
const val LOST_KEYS = 12

/** The dimmed keys: the first page's first [LOST_KEYS], `across` to a row. */
fun lostKeys(deck: Deck, across: Int = 3): List<List<String>> =
    deck.pages.firstOrNull()?.keys.orEmpty().take(LOST_KEYS).map { it.label }.chunked(across)

@Composable
fun LostPc(deck: Deck, why: String, onTryAgain: () -> Unit, onPairAgain: () -> Unit, trying: Boolean = false) {
    BoxWithConstraints(Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(Space.x4)) {
        if (onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())) {
            // On its side the banner stands beside the deck, so the deck still shows
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(Space.x4)) {
                Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(Space.x3)) {
                    DimmedDeck(deck, 4, Modifier.weight(1f))
                    PanicElsewhere()
                }
                Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) { LostBanner(why, trying, onTryAgain, onPairAgain) }
            }
        } else {
            Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(Space.x3)) {
                LostBanner(why, trying, onTryAgain, onPairAgain)
                DimmedDeck(deck, 3, Modifier.weight(1f))
                PanicElsewhere()
            }
        }
    }
}

/** The deck as it was, a shade down, while the phone reaches its PC: seen at once, and
 *  pressed only once the PC is there (a tap now would go nowhere). */
@Composable
fun ReachingDeck(words: String, deck: @Composable () -> Unit) {
    Box(Modifier.fillMaxSize().background(Midnight.bg)) {
        Box(Modifier.alpha(0.75f).clearAndSetSemantics { }) { deck() }
        Box(
            Modifier.fillMaxSize()
                .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent().changes.forEach { it.consume() } } }
                .semantics { contentDescription = words; liveRegion = LiveRegionMode.Polite },
        )
    }
}

/** What happened, the likely reason, and a way back: the words scroll, never the buttons. */
@Composable
private fun LostBanner(why: String, trying: Boolean, onTryAgain: () -> Unit, onPairAgain: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().background(Midnight.surface2, Shapes.m).border(1.dp, Midnight.warnText, Shapes.m).padding(Space.x4),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        // Read out once, as it comes; not again at each try
        Column(Modifier.weight(1f, fill = false).semantics { liveRegion = LiveRegionMode.Polite }.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            BasicText(t("Can't reach the PC"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.warnText, fontSize = Type.subtitle, fontWeight = FontWeight.Bold))
            // What the PC or the link said, where it says more than the title; the likely reason otherwise
            val said = why.takeUnless { it.isBlank() || it == LOST_THE_PC || it.startsWith("Can't reach the PC") }
            BasicText(t(said ?: "Your PC may be asleep, or off this Wi-Fi."), style = TextRole.bodyL)
            BasicText(t("Trying again by itself. You don't have to do anything."), style = TextRole.muted)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            Box(Modifier.weight(1f)) { Button(if (trying) "Trying…" else "Try again", Midnight.accent, Midnight.onAccent, onTryAgain) }
            Box(Modifier.weight(1f)) { Button("Pair again", Midnight.surface3, Midnight.text, onPairAgain) }
        }
    }
}

/** The deck, dimmed: seen, never pressed, and quiet for TalkBack. Rows past the room are cut off. */
@Composable
private fun DimmedDeck(deck: Deck, across: Int, modifier: Modifier) {
    Box(modifier.fillMaxWidth().clipToBounds()) {
        Column(
            Modifier.wrapContentHeight(Alignment.Top, unbounded = true).alpha(0.35f).clearAndSetSemantics { },
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            lostKeys(deck, across).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    row.forEach { label ->
                        Box(Modifier.weight(1f).aspectRatio(1f).background(Midnight.surface1, Shapes.m), contentAlignment = Alignment.Center) {
                            BasicText(label, maxLines = 2, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.caption, textAlign = TextAlign.Center), modifier = Modifier.padding(Space.x1))
                        }
                    }
                    repeat(across - row.size) { Box(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/** Panic's place: it can't reach the PC from here, so it says what can. */
@Composable
private fun PanicElsewhere() {
    Column(
        Modifier.fillMaxWidth().heightIn(min = 64.dp).border(2.dp, Midnight.panic, Shapes.m).padding(Space.x3),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(t("Panic can't reach the PC"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.bodyL, fontWeight = FontWeight.Bold))
        BasicText(t("On the PC, Ctrl+Alt+P runs Panic too."), style = TextRole.muted)
    }
}
