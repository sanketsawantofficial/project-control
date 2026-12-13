package dev.projectcontrol.deck.link

import kotlin.io.encoding.Base64
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The pairing secret, sealed before it is stored (plan 5.24). On Android the key lives in
 * the Android Keystore, Android's own safe for keys (there since Android 6): it never
 * leaves it, so a copy of the app's files alone can't open the secret. AES-GCM from the
 * system's own crypto, never our own; a changed or foreign box fails to open.
 *
 * [key] gives the key to seal with (made on first use); a test gives a stand-in.
 */
class SecretBox(private val key: () -> SecretKey?) {
    /** The sealed secret as text (its nonce first), or null if the key can't be had. */
    fun seal(secret: String): String? = runCatching {
        val cipher = Cipher.getInstance(MODE)
        cipher.init(Cipher.ENCRYPT_MODE, key() ?: return null) // the key store picks the nonce
        val sealed = cipher.iv + cipher.doFinal(secret.toByteArray(Charsets.UTF_8))
        Base64.encode(sealed)
    }.getOrNull()

    /** The secret, or null if [sealed] wasn't sealed by this key or was changed. */
    fun open(sealed: String): String? = runCatching {
        val bytes = Base64.decode(sealed)
        if (bytes.size <= NONCE) return null
        val cipher = Cipher.getInstance(MODE)
        cipher.init(Cipher.DECRYPT_MODE, key() ?: return null, GCMParameterSpec(128, bytes, 0, NONCE))
        String(cipher.doFinal(bytes, NONCE, bytes.size - NONCE), Charsets.UTF_8)
    }.getOrNull()

    private companion object {
        const val MODE = "AES/GCM/NoPadding"
        const val NONCE = 12
    }
}

/** How the pairing store keeps the secret: only ever sealed. */
object SecretKeep {
    /** The sealed secret's name in the store. */
    const val SEALED = "secretSealed"

    /** The name a plain secret had before 0.75.0: read once, sealed, then removed. */
    const val PLAIN = "secret"

    /** What to store for [secret]: its sealed form under [SEALED]; null if it can't be sealed
     *  (then nothing is stored, and the phone pairs again next time). */
    fun entry(secret: String, box: SecretBox): Pair<String, String>? = box.seal(secret)?.let { SEALED to it }

    /** The stored secret: the sealed one, or an old plain one to be sealed and removed. */
    fun read(stored: (String) -> String?, box: SecretBox): String? =
        stored(SEALED)?.let(box::open) ?: stored(PLAIN)
}
