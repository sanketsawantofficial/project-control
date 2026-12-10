package dev.projectcontrol.deck.ui

import androidx.compose.runtime.Composable

// The pictures and tests on a computer have no Back button
@Composable
actual fun CloseOnBack(enabled: Boolean, onBack: () -> Unit) {}
