package dev.projectcontrol.deck.link

/** HMAC-SHA256, from each system's own crypto library: never our own. */
internal expect fun hmacSha256(key: ByteArray, data: ByteArray): ByteArray
