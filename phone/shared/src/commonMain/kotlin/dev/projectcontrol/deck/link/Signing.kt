// The link between the phone and the PC: the signing that proves this phone is paired.
//
// At pairing, the PC gives the phone a secret over the encrypted link
// (docs/rebuild-architecture.md, "The link"). Each time the phone connects, it proves it
// holds that secret by signing the PC's fresh challenge: HMAC-SHA256 of the exact text
// (UTF-8), in base64url without padding. The worked examples in
// tests/vectors/signing.json must hold in Python, Rust and Kotlin alike.
package dev.projectcontrol.deck.link

import kotlin.io.encoding.Base64

/** A secret that isn't base64url text: it can't sign anything. */
class BadSecret : IllegalArgumentException("A pairing secret must be base64url text.")

private val base64url = Base64.UrlSafe.withPadding(Base64.PaddingOption.ABSENT)

private fun key(secret: String): ByteArray {
    val bytes =
        try {
            base64url.decode(secret.trimEnd('='))
        } catch (_: IllegalArgumentException) {
            throw BadSecret()
        }
    if (bytes.isEmpty()) throw BadSecret()
    return bytes
}

/** The signature on a text, under a pairing secret. */
fun sign(secret: String, text: String): String =
    base64url.encode(hmacSha256(key(secret), text.encodeToByteArray()))
