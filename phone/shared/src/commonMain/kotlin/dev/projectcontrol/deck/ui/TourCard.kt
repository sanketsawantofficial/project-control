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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The three cards, in order: a title and one line each. */
val TOUR = listOf(
    "Your keys" to "Tap a key to use it. It lights up only once OBS says it worked.",
    "The bar" to "Mic, the keys you pin, and Undo stay at the bottom on every page.",
    "Panic" to "Panic hides your stream at once. Undo brings everything back.",
)

/** The card after `step`, or null once the tour is over. */
fun nextTourStep(step: Int): Int? = (step + 1).takeIf { it < TOUR.size }

@Composable
fun TourCard(step: Int, onNext: () -> Unit, onSkip: () -> Unit) {
    val (title, words) = TOUR.getOrNull(step) ?: return
    Column(
        Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp)
            .background(Midnight.surface2, RoundedCornerShape(Radius.m))
            .border(1.dp, Midnight.accent, RoundedCornerShape(Radius.m))
            .padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        BasicText(
            t(title) + "  ·  ${step + 1}/${TOUR.size}",
            style = TextStyle(color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold),
        )
        BasicText(t(words), style = TextStyle(color = Midnight.text2, fontSize = Type.body))
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End)) {
            TourButton(t("Skip"), false, onSkip)
            TourButton(t(if (nextTourStep(step) == null) "Done" else "Next"), true, onNext)
        }
    }
}

@Composable
private fun TourButton(words: String, main: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(color = if (main) Midnight.bg else Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
        modifier = Modifier
            .heightIn(min = 44.dp)
            .background(if (main) Midnight.accent else Midnight.surface3, RoundedCornerShape(Radius.s))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 12.dp),
    )
}
