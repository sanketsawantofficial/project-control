// Kick chat, read from Kick's public chat feed, no account. Chat goes from Kick to this
// phone only, and is shown as plain text.
package dev.projectcontrol.deck.chat

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

const val KICK_SOCKET = "wss://ws-us2.pusher.com/app/32cbd69e4b950bf97679?protocol=7&client=js&version=8.4.0&flash=false"
const val KICK_CHANNEL_PAGE = "https://kick.com/api/v2/channels/"
const val KICK_MESSAGE = "App\\Events\\ChatMessageEvent"
private val KICK_NAME = Regex("[a-z0-9_-]{3,25}")
private val KICK_EMOTE = Regex("\\[emote:\\d+:([^\\]]{1,40})\\]")

/** A Kick channel's name from "Name" or a kick.com/name link, or null. */
fun kickChannel(text: String): String? {
    var words = text.trim()
    if ("kick.com/" in words) words = words.substringAfter("kick.com/").substringBefore('/').substringBefore('?')
    val name = words.trimStart('@').lowercase()
    return name.takeIf { KICK_NAME.matches(it) }
}

/** The chat room's number in Kick's channel page, or null. */
fun kickRoom(page: String): Long? = runCatching {
    val room = (Json.parseToJsonElement(page) as JsonObject)["chatroom"] as JsonObject
    (room["id"] as JsonPrimitive).content.toLong()
}.getOrNull()

/** A chat message from Kick's feed (its data is JSON inside a string), or null. */
fun parseKick(raw: String): ChatLine? {
    val data = runCatching { Json.parseToJsonElement(raw) as? JsonObject }.getOrNull() ?: return null
    val sender = data["sender"] as? JsonObject ?: return null
    val name = (sender["username"] as? JsonPrimitive)?.contentOrNull.orEmpty()
    val color = ((sender["identity"] as? JsonObject)?.get("color") as? JsonPrimitive)?.contentOrNull.orEmpty()
        .takeIf { Regex("#[0-9A-Fa-f]{6}").matches(it) }.orEmpty()
    val content = (data["content"] as? JsonPrimitive)?.contentOrNull.orEmpty()
    val text = tidy(KICK_EMOTE.replace(content) { ":${it.groupValues[1]}:" })
    if (name.isEmpty() || text.isEmpty()) return null
    return ChatLine(name.take(40), text, color, "kick")
}
