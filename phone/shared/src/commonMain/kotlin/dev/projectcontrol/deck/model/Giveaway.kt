// The giveaway open on the PC (plan 7.8), as the PC's "state" message says it: how many
// have entered and who won, never the names of everyone in. Drawing stays a held press.
package dev.projectcontrol.deck.model

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

data class GiveawayNow(
    /** Taking entries now; false once its time is up and it waits for End on the PC. */
    val taking: Boolean,
    val keyword: String,
    val count: Int,
    /** The latest winner, and their site's name ("Twitch"); empty before a draw. */
    val winner: String,
    val winnerSite: String,
    /** Someone who entered hasn't been drawn yet. */
    val canDraw: Boolean,
)

/** The open giveaway in a state message; null when none is open, or the PC is older. */
fun giveawayOf(state: JsonObject?): GiveawayNow? {
    val g = state?.get("giveaway") as? JsonObject ?: return null
    fun text(name: String) = (g[name] as? JsonPrimitive)?.contentOrNull.orEmpty()
    fun flag(name: String) = (g[name] as? JsonPrimitive)?.booleanOrNull == true
    if (!flag("open")) return null
    val winner = g["winner"] as? JsonObject
    fun winnerText(name: String) = (winner?.get(name) as? JsonPrimitive)?.contentOrNull.orEmpty()
    return GiveawayNow(
        taking = flag("taking"),
        keyword = text("keyword").take(30),
        count = ((g["count"] as? JsonPrimitive)?.intOrNull ?: 0).coerceAtLeast(0),
        winner = winnerText("name").take(40),
        winnerSite = when (winnerText("platform")) { "youtube" -> "YouTube"; "kick" -> "Kick"; "" -> ""; else -> "Twitch" },
        canDraw = flag("canDraw"),
    )
}

/** The strip's line: "Giveaway: 23 entries. Type !join to enter." */
fun giveawayLine(g: GiveawayNow): String {
    val entries = if (g.count == 1) "1 entry" else "${g.count} entries"
    val then = if (g.taking) "Type ${g.keyword} to enter." else "Entries are closed."
    return "Giveaway: $entries. $then"
}

/** The winner's line, or empty before a draw: "Winner: ana (Twitch)". */
fun giveawayWinner(g: GiveawayNow): String =
    if (g.winner.isEmpty()) "" else "Winner: ${g.winner}" + if (g.winnerSite.isEmpty()) "" else " (${g.winnerSite})"
