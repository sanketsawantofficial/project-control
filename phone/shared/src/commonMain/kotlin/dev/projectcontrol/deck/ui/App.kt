// The phone app's screens. For now, one: what this app is and that it's being built.
// The Deck, pairing and the rest arrive one module at a time (docs/rebuild.md, R4).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun App(name: String, version: String) {
    Box(Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().padding(24.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            BasicText(
                name,
                style = TextStyle(color = Midnight.text, fontSize = 28.sp, fontWeight = FontWeight.SemiBold),
            )
            BasicText(
                "Version $version. The new app is being built; the one on the download page " +
                    "is still the one to use.",
                style = TextStyle(color = Midnight.text2, fontSize = 16.sp, lineHeight = 24.sp),
            )
            Box(Modifier.fillMaxWidth().height(1.dp).background(Midnight.line2))
        }
    }
}
