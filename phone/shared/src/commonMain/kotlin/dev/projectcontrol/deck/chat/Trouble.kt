// When a chat source stops working (plan 5.25): YouTube and Kick are read from their own
// sites, which can change at any time (quality plan W1). Chat then says so in plain words,
// never a silent "Waiting for chat…".
package dev.projectcontrol.deck.chat

const val YOUTUBE_CHANGED = "YouTube chat stopped: the site changed"
const val KICK_CHANGED = "Kick chat stopped: the site changed"
const val KICK_TURNED_AWAY = "Kick chat stopped: Kick isn't letting the phone in"
const val TWITCH_UNREACHABLE = "Twitch chat stopped: the phone can't reach Twitch"

/** Twitch counts as stopped after this many failed tries in a row (5 s apart). */
const val TWITCH_TRIES = 3

/** The chat page's note: each source's trouble, one line each, in a fixed order. */
fun troubleLines(trouble: Map<String, String>): List<String> =
    listOf("twitch", "youtube", "kick").mapNotNull { trouble[it] }
