// Kick chat, read from Kick's public chat feed, no account. Chat goes from Kick to this
// phone only, and is shown as plain text.
package dev.projectcontrol.deck.chat

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** Kick's chat key on 13 Dec 2026; Kick changes it now and then, so the phone asks Kick
 *  for the current one first (KICK_REALTIME) and uses this only when that fails. */
const val KICK_KEY = "34bf7a0ff419a2a775b9"
const val KICK_CLUSTER = "us2"
/** Where Kick's own web page asks which chat server and key to use. */
const val KICK_REALTIME = "https://web.kick.com/api/v1/realtime/channels/"

/** The chat server's address for a key and cluster. */
fun kickSocket(key: String = KICK_KEY, cluster: String = KICK_CLUSTER): String =
    "wss://ws-$cluster.pusher.com/app/$key?protocol=7&client=js&version=8.4.0&flash=false"

const val KICK_SOCKET = "wss://ws-us2.pusher.com/app/$KICK_KEY?protocol=7&client=js&version=8.4.0&flash=false"

/** What the phone sends to ask Kick for its chat server: only the kind it can read. */
fun kickRealtimeAsk(clientId: String): String =
    """{"client":{"id":"$clientId","type":"web"},"capabilities":{"accepted_providers":[{"provider":"pusher"}]}}"""

/** (key, cluster) from Kick's answer about its chat server, or null. */
fun kickPusher(answer: String): Pair<String, String>? = runCatching {
    val connections = ((Json.parseToJsonElement(answer) as JsonObject)["data"] as JsonObject)["connections"] as kotlinx.serialization.json.JsonArray
    connections.firstNotNullOfOrNull { entry ->
        val connection = entry as? JsonObject ?: return@firstNotNullOfOrNull null
        if ((connection["provider"] as? JsonPrimitive)?.contentOrNull != "pusher") return@firstNotNullOfOrNull null
        val credentials = connection["credentials"] as? JsonObject ?: return@firstNotNullOfOrNull null
        val key = (credentials["app_key"] as? JsonPrimitive)?.contentOrNull.orEmpty()
        val cluster = (credentials["cluster"] as? JsonPrimitive)?.contentOrNull.orEmpty()
        if (Regex("[a-f0-9]{10,40}").matches(key) && Regex("[a-z0-9-]{2,12}").matches(cluster)) key to cluster else null
    }
}.getOrNull()

/** The channel's own number in Kick's channel page (not the chat room's), or null. */
fun kickChannelId(page: String): Long? = runCatching {
    ((Json.parseToJsonElement(page) as JsonObject)["id"] as JsonPrimitive).content.toLong()
}.getOrNull()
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
