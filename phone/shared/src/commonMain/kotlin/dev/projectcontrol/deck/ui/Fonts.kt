package dev.projectcontrol.deck.ui

import androidx.compose.ui.text.font.FontFamily

/**
 * The one typeface on the phone, the PC and the website (plan 4.19): IBM Plex Sans, under
 * the SIL Open Font License, bundled, never loaded from the internet. The Android app sets
 * these from its own font files before the first screen; until then (and in tests) the
 * system's font stands in. Words Plex has no letters for (Hindi) fall back to the system.
 */
object AppFonts {
    var sans: FontFamily = FontFamily.Default
    var mono: FontFamily = FontFamily.Monospace
}
