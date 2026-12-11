package dev.projectcontrol.deck.ui

import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap

// The jvm build runs the tests and the phone's pictures: Skia reads the PNG, as on a screen.
internal actual fun decodePicture(png: ByteArray): ImageBitmap? =
    runCatching { org.jetbrains.skia.Image.makeFromEncoded(png).toComposeImageBitmap() }.getOrNull()
