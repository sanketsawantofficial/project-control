package dev.projectcontrol.deck.ui

import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.graphics.ImageBitmap
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi

/** A small PNG made into a picture to draw; null if it isn't one. */
internal expect fun decodePicture(png: ByteArray): ImageBitmap?

/**
 * Keys' own pictures (a picture picked on the PC, or a program's icon), sent by the PC once
 * each as `key_picture` messages. A key's icon names one as `picture:<16 hex digits>`; until it
 * arrives, or if it never does, the key shows its usual icon.
 */
object KeyPictures {
    private val shown = mutableStateMapOf<String, ImageBitmap>()

    /** 16 lowercase hex digits, as the PC makes them: never a path. */
    fun isId(id: String): Boolean = id.length == 16 && id.all { it in '0'..'9' || it in 'a'..'f' }

    /** The PNG of a `key_picture` message, if its id and contents are sound. */
    @OptIn(ExperimentalEncodingApi::class)
    fun png(id: String, base64: String): ByteArray? {
        if (!isId(id) || base64.length > 200_000) return null
        return runCatching { Base64.decode(base64) }.getOrNull()
    }

    fun add(id: String, base64: String) {
        val png = png(id, base64) ?: return
        decodePicture(png)?.let { shown[id] = it }
    }

    /** The picture this icon names, once it's here. */
    fun of(icon: String): ImageBitmap? {
        val id = icon.removePrefix("picture:")
        return if (id.length != icon.length && isId(id)) shown[id] else null
    }
}
