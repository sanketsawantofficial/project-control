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
    private val shown = mutableStateMapOf<String, KeyPicture>()

    /** 16 lowercase hex digits, as the PC makes them: never a path. */
    fun isId(id: String): Boolean = id.length == 16 && id.all { it in '0'..'9' || it in 'a'..'f' }

    /** The PNG of a `key_picture` message, if its id and contents are sound. */
    @OptIn(ExperimentalEncodingApi::class)
    fun png(id: String, base64: String): ByteArray? {
        if (!isId(id) || base64.length > 200_000) return null
        return runCatching { Base64.decode(base64) }.getOrNull()
    }

    fun add(id: String, base64: String, frames: Int = 1, ms: Int = 0) {
        val png = png(id, base64) ?: return
        decodePicture(png)?.let { shown[id] = KeyPicture.of(it, frames, ms) }
    }

    /** The picture this icon names, once it's here. */
    fun of(icon: String): KeyPicture? {
        val id = icon.removePrefix("picture:")
        return if (id.length != icon.length && isId(id)) shown[id] else null
    }
}

/**
 * A key's own picture: one frame, or a GIF's frames one under another, each shown [ms]
 * (plan 9.16). Anything the PC says that doesn't fit the strip makes it a still picture.
 */
class KeyPicture private constructor(val strip: ImageBitmap, val frames: Int, val ms: Int) {
    /** One frame's height in the strip. */
    val frameHeight: Int get() = strip.height / frames

    /** The frame that shows this long after the picture first did. */
    fun frameAt(elapsedMs: Long): Int = frameAt(elapsedMs, frames, ms)

    companion object {
        const val MAX_FRAMES = 48

        fun of(strip: ImageBitmap, frames: Int, ms: Int): KeyPicture =
            if (moves(strip.height, frames, ms)) KeyPicture(strip, frames, ms) else KeyPicture(strip, 1, 0)

        /** The frame of [frames], each shown [ms], that shows [elapsedMs] in. */
        fun frameAt(elapsedMs: Long, frames: Int, ms: Int): Int =
            if (frames < 2 || ms <= 0) 0 else ((elapsedMs.coerceAtLeast(0) / ms) % frames).toInt()

        /** Whether a strip this tall plays as [frames] frames of [ms] each. */
        fun moves(height: Int, frames: Int, ms: Int): Boolean =
            frames in 2..MAX_FRAMES && ms in 20..5000 && height % frames == 0 && height / frames > 0
    }
}
