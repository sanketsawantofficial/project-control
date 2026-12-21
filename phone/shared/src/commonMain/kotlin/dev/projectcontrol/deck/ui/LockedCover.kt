// Locked (plan 5.18): a cover over the keys takes every tap; holding it unlocks. Panic, the
// mic and Undo on the bar keep working.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

@Composable
fun BoxScope.LockedCover(onUnlock: () -> Unit) {
    val unlockWords = t("Deck locked. Press and hold to unlock")
    val unlockLabel = t("Unlock")
    Box(
        Modifier.matchParentSize()
            .background(Midnight.bg.copy(alpha = 0.72f), Shapes.l)
            .pointerInput(Unit) { detectTapGestures(onLongPress = { onUnlock() }) }
            .semantics { contentDescription = unlockWords; onLongClick(label = unlockLabel) { onUnlock(); true } },
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            Icon("lock", Midnight.text, 32.dp)
            BasicText(unlockWords, style = TextRole.bodyL)
        }
    }
}
