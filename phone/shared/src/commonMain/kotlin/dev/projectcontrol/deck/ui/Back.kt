package dev.projectcontrol.deck.ui

import androidx.compose.runtime.Composable

/**
 * The phone's Back closes what you opened (a sheet, the deck list, More), the most recent
 * first, before it leaves the app (Material 3; plan 4.6). Android only: elsewhere a no-op.
 */
@Composable
expect fun CloseOnBack(enabled: Boolean, onBack: () -> Unit)
