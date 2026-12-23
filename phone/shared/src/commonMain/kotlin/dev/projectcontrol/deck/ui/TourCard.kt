// First time on the phone (module 56): three short cards (keys, the bar, Panic) over the
// bottom of the deck. Skip is always there, and the keys stay usable underneath.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.model.Deck

/** The key the tour's first card rings, waiting for a real press; null after it. */
val LocalTourRing = androidx.compose.runtime.compositionLocalOf<String?> { null }

/** The three cards, in order: a title and one line each. */
val TOUR = listOf(
    "Try a key" to "Tap the ringed key, or any key. It lights up only once the PC says it worked.",
    "The bar" to "Mic, the keys you pin, and Undo stay at the bottom on every page.",
    "Panic" to "Panic hides your stream at once. Undo brings everything back.",
)

const val NO_KEYS_YET = "No keys yet. Add some on your PC and they come here by themselves."

/** One page with nothing on it, in a deck that has keys elsewhere. */
const val PAGE_EMPTY = "Nothing on this page yet. Add keys to it on your PC."

/** Whether no page of the deck has a key: the PC is still in its first setup. */
fun noKeysYet(deck: Deck): Boolean = deck.pages.none { page -> page.keys.any { it.kind != "none" } }

/** The card after `step`, or null once the tour is over. */
fun nextTourStep(step: Int): Int? = (step + 1).takeIf { it < TOUR.size }

@Composable
fun TourCard(step: Int, onNext: () -> Unit, onSkip: () -> Unit) {
    val (title, words) = TOUR.getOrNull(step) ?: return
    Column(
        Modifier
            .fillMaxWidth()
            .padding(vertical = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .border(1.dp, Midnight.accent, Shapes.m)
            .padding(Space.x3),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        BasicText(
            t(title) + "  ·  ${step + 1}/${TOUR.size}",
            style = TextRole.heading,
        )
        BasicText(t(words), style = TextRole.muted)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.x2, Alignment.End)) {
            TourButton(t("Skip"), false, onSkip)
            // The first card moves on with a real press; Next stays for anyone who can't
            TourButton(t(if (nextTourStep(step) == null) "Done" else "Next"), step != 0, onNext)
        }
    }
}

@Composable
internal fun TourButton(words: String, main: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(fontFamily = AppFonts.sans, color = if (main) Midnight.bg else Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
        modifier = Modifier
            .heightIn(min = 44.dp)
            .background(if (main) Midnight.accent else Midnight.surface3, Shapes.s)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = Space.x4, vertical = Space.x3),
    )
}

/**
 * What's new, once after an update (plan 6.94): the version this phone last opened, when it
 * differs from this one; null on a first start or when it's the same. A phone already
 * paired but with no version kept came from a build before this one: an update, from a
 * version not known (""), like the PC does with a deck already there.
 */
fun updatedFrom(seen: String?, now: String, paired: Boolean = false): String? = when {
    seen == null -> if (paired) "" else null
    seen.isBlank() || seen == now -> null
    else -> seen
}

/** The Updated card, once after an update and never while live: a link to what changed, and Close. */
@Composable
fun UpdatedCard(version: String, onWhatsNew: () -> Unit, onClose: () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .padding(vertical = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .border(1.dp, Midnight.accent, Shapes.m)
            .padding(Space.x3),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        BasicText(t("Updated") + "  ·  $version", style = TextRole.heading)
        BasicText(t("See what changed in this version on the website."), style = TextRole.muted)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.x2, Alignment.End)) {
            TourButton(t("Close"), false, onClose)
            TourButton(t("What's new"), true, onWhatsNew)
        }
    }
}
