// The phone's half of pairing and signing in, as docs/rebuild-architecture.md ("The link,
// as built") and the PC (pc/link/src/pairing.rs) do it. Checked against
// tests/vectors/pairing.json, which scripts/link-vectors.mjs made from the spec.
package dev.projectcontrol.deck.link

import kotlin.io.encoding.Base64

/** The link version this phone speaks. */
const val LINK_VERSION = 2

private val base64url = Base64.UrlSafe.withPadding(Base64.PaddingOption.ABSENT)

/** What the PC's QR code says: where to find it, which certificate to trust, the ticket. */
data class PairInvite(
    val hosts: List<String>,
    val port: Int,
    val fingerprint: String,
    val ticket: String,
    val pcName: String,
)

/**
 * Read the QR code's link (`https://…/pair#v=2&h=…&p=…&f=…&t=…&n=…`). Null if it isn't
 * one of ours, or is from a newer app.
 */
fun readInvite(link: String): PairInvite? {
    val fragment = link.substringAfter('#', "")
    if (fragment.isEmpty()) return null
    val parts = fragment.split('&').mapNotNull { part ->
        val at = part.indexOf('=')
        if (at <= 0) null else part.substring(0, at) to part.substring(at + 1)
    }.toMap()
    if (parts["v"] != LINK_VERSION.toString()) return null
    val hosts = parts["h"]?.split(',')?.filter { it.isNotBlank() }.orEmpty()
    val port = parts["p"]?.toIntOrNull()?.takeIf { it in 1..65535 } ?: return null
    val fingerprint = parts["f"]?.takeIf { decodes(it, 32) } ?: return null
    val ticket = parts["t"]?.takeIf { decodes(it, 16) } ?: return null
    if (hosts.isEmpty()) return null
    return PairInvite(hosts, port, fingerprint, ticket, percentDecode(parts["n"].orEmpty()))
}

private fun decodes(text: String, bytes: Int): Boolean =
    runCatching { base64url.decode(text).size == bytes }.getOrDefault(false)

/** %XX escapes, as UTF-8. A broken escape is kept as written. */
private fun percentDecode(text: String): String {
    val out = ArrayList<Byte>()
    var i = 0
    while (i < text.length) {
        val c = text[i]
        val hex = if (c == '%' && i + 2 < text.length + 0 && i + 2 <= text.length - 1) text.substring(i + 1, i + 3).toIntOrNull(16) else null
        if (hex != null) {
            out.add(hex.toByte())
            i += 3
        } else {
            c.toString().encodeToByteArray().forEach { out.add(it) }
            i += 1
        }
    }
    return out.toByteArray().decodeToString()
}

/** What the phone commits to before it sees the PC's nonce. */
fun pairCommit(phoneNonce: ByteArray): String =
    base64url.encode(sha256("deck-pair-commit/1".encodeToByteArray() + phoneNonce))

/** The six digits both screens show when pairing without the camera. */
fun pairCode(fingerprint: ByteArray, phoneNonce: ByteArray, pcNonce: ByteArray): String {
    val digest = sha256("deck-pair-code/1".encodeToByteArray() + fingerprint + phoneNonce + pcNonce)
    val number = ((digest[0].toLong() and 0xFF) shl 24) or ((digest[1].toLong() and 0xFF) shl 16) or
        ((digest[2].toLong() and 0xFF) shl 8) or (digest[3].toLong() and 0xFF)
    return (number % 1_000_000).toString().padStart(6, '0')
}

/** The proof a paired phone sends to sign in: the PC's challenge signed with its secret. */
fun signInProof(secret: String, challenge: String, fingerprint: String): String =
    sign(secret, "deck-auth/1\n$challenge\n$fingerprint")

/** base64url without padding, as every binary value on the link. */
fun decode64(text: String): ByteArray = base64url.decode(text)

/** Bytes as base64url without padding. */
fun encode64(bytes: ByteArray): String = base64url.encode(bytes)
