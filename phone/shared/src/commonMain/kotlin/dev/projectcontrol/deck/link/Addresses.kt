// The addresses this phone knows its PC by.
package dev.projectcontrol.deck.link

/** Why the link ended, in the app's words. The screens add that they try again by themselves. */
const val PC_CLOSED = "The PC app closed. Your stream carries on."
const val LOST_THE_PC = "Lost the PC. Your stream carries on."

/** How many are kept: each one tried that nobody answers costs seconds, and a router that
 *  gives the PC a new address now and then would grow the list for ever. */
const val ADDRESSES_KEPT = 4

/** The addresses to keep once the PC was found at `found`: that one first, then the newest
 *  known. An IPv6 one that 1.0.0-beta.11 and older saved goes: it closed the app at every start. */
fun addressesNow(found: String, known: List<String>): List<String> =
    (listOf(found) + known).filter { homeAddress(it) != null }.distinct().take(ADDRESSES_KEPT)

/** An IPv4 address as text, or null: the PC listens on IPv4 only, and an IPv6 one from the
 *  network's own list ("fe80::1%wlan0") isn't something to connect to. */
fun homeAddress(text: String?): String? =
    text?.takeIf { it.split('.').let { parts -> parts.size == 4 && parts.all { part -> part.toIntOrNull() in 0..255 } } }
