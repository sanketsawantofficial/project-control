package dev.projectcontrol.deck.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density

/** Android's text size at [percent] (Settings › Display › Font size): every sp grows, dp
 *  stays. The one way the tests and the phone's pictures set it (plan 8.19). */
@Composable
fun AtTextSize(percent: Int, content: @Composable () -> Unit) {
    val base = LocalDensity.current
    CompositionLocalProvider(LocalDensity provides Density(base.density, percent / 100f), content = content)
}
