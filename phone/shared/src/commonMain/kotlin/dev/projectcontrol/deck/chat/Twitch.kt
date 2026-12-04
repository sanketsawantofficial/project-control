// Twitch chat, read anonymously from Twitch's public chat server. Chat goes from Twitch to
// this phone only, and is shown as plain text.
package dev.projectcontrol.deck.chat

/** One chat message: who, what, their name's colour (#RRGGBB) or "", and where from. */
/** One chat message; [paid] for Bits on Twitch and Super Chats on YouTube. */
data class ChatLine(val name: String, val text: String, val color: String, val platform: String = "twitch", val paid: Boolean = false)

/** Many spaces in a row become one, and the text is cut at [MAX_TEXT]. */
fun tidy(text: String): String = text.split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString(" ").take(MAX_TEXT)

const val MAX_TEXT = 500

/** A channel name as Twitch takes it: lowercase letters, digits and _, or null. */
fun twitchChannel(text: String): String? {
    val name = text.trim().removePrefix("https://").removePrefix("www.").removePrefix("twitch.tv/").removePrefix("#").lowercase()
    return name.takeIf { Regex("[a-z0-9_]{3,25}").matches(it) }
}

/** One line from Twitch's chat server, or null if it isn't a chat message. */
fun parseTwitchLine(line: String): ChatLine? {
    val tags = mutableMapOf<String, String>()
    var rest = line
    if (rest.startsWith("@")) {
        val space = rest.indexOf(' ').takeIf { it > 0 } ?: return null
        for (pair in rest.substring(1, space).split(';')) {
            val key = pair.substringBefore('=')
            val value = pair.substringAfter('=', "")
            tags[key] = value.replace("\\s", " ").replace("\\:", ";").replace("\\\\", "\\")
        }
        rest = rest.substring(space + 1)
    }
    if (!rest.startsWith(":")) return null
    val prefix = rest.substring(1).substringBefore(' ')
    val afterPrefix = rest.substring(1).substringAfter(' ', "")
    if (afterPrefix.substringBefore(' ') != "PRIVMSG") return null
    var text = afterPrefix.substringAfter(" :", "")
    if (text.startsWith("\u0001ACTION ") && text.endsWith("\u0001")) text = text.substring(8, text.length - 1)
    val name = tags["display-name"].orEmpty().ifEmpty { prefix.substringBefore('!') }
    val color = tags["color"].orEmpty().takeIf { Regex("#[0-9A-Fa-f]{6}").matches(it) }.orEmpty()
    text = text.split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString(" ").take(MAX_TEXT)
    if (name.isEmpty() || text.isEmpty()) return null
    val bits = tags["bits"]?.toIntOrNull() ?: 0
    return ChatLine(name.take(40), text, color, paid = bits > 0)
}
