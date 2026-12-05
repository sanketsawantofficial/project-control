package dev.projectcontrol.deck.ui

import androidx.compose.ui.graphics.ImageBitmap

// The jvm build runs the tests only: no screen, so no pictures to draw.
internal actual fun decodePicture(png: ByteArray): ImageBitmap? = null
