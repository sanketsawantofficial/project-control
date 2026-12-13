// YouTube live chat, read from YouTube's own public pages (no account, no key: the pages
// anyone opens). Chat goes from YouTube to this phone only, and is shown as plain text.
package dev.projectcontrol.deck.chat

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

const val YOUTUBE = "https://www.youtube.com"

/** Where to look for a stream: a video's id, or a channel's live page. */
sealed class YouTubeTarget {
    data class Video(val id: String) : YouTubeTarget()
    data class Channel(val livePage: String) : YouTubeTarget()
}

private val VIDEO = Regex("[A-Za-z0-9_-]{6,20}")
private val HANDLE = Regex("@[A-Za-z0-9._-]{3,30}")
private val CHANNEL_ID = Regex("UC[A-Za-z0-9_-]{22}")
private val OLD_NAME = Regex("[A-Za-z0-9._-]{1,100}")

/** What the person typed (a stream link, a channel link, or "@name") as somewhere to look. */
fun youtubeTarget(text: String): YouTubeTarget? {
    var words = text.trim()
    if (words.isEmpty()) return null
    if (!words.contains("://") && !words.startsWith("@") && words.contains("/")) words = "https://$words"
    if (words.contains("://")) {
        val rest = words.substringAfter("://")
        val host = rest.substringBefore('/').substringBefore('?').lowercase().removePrefix("www.").removePrefix("m.")
        val path = rest.substringAfter('/', "").substringBefore('?').trim('/').split('/').filter { it.isNotEmpty() }
        val query = rest.substringAfter('?', "")
        var video = ""
        if (host == "youtu.be") {
            video = path.firstOrNull().orEmpty()
        } else if (host == "youtube.com") {
            video = query.split('&').firstOrNull { it.startsWith("v=") }?.removePrefix("v=").orEmpty()
            if (video.isEmpty() && path.size == 2 && path[0] == "live") video = path[1]
            if (video.isEmpty() && path.firstOrNull()?.startsWith("@") == true) words = path[0]
            // youtube.com/channel/UC…, /c/name and /user/name: older channel links, still common
            if (video.isEmpty() && path.size >= 2 && path[0] == "channel" && CHANNEL_ID.matches(path[1])) {
                return YouTubeTarget.Channel("$YOUTUBE/channel/${path[1]}/live")
            }
            if (video.isEmpty() && path.size >= 2 && (path[0] == "c" || path[0] == "user") && OLD_NAME.matches(path[1])) {
                return YouTubeTarget.Channel("$YOUTUBE/${path[0]}/${path[1]}/live")
            }
        }
        if (video.isNotEmpty() && VIDEO.matches(video)) return YouTubeTarget.Video(video)
        if (!words.startsWith("@")) return null
    }
    // A channel's id on its own (UC and 22 more), as YouTube Studio shows it
    if (CHANNEL_ID.matches(words)) return YouTubeTarget.Channel("$YOUTUBE/channel/$words/live")
    // A handle typed with a space ("Riya Plays"): handles have none, so try it without
    words = words.replace(" ", "")
    val handle = if (words.startsWith("@")) words else "@$words"
    return if (HANDLE.matches(handle)) YouTubeTarget.Channel("$YOUTUBE/$handle/live") else null
}

private val VIDEO_ID = Regex("\"videoId\":\"([A-Za-z0-9_-]{11})\"|watch\\?v=([A-Za-z0-9_-]{11})")
private val STREAM_ID = Regex("\"(?:videoId|contentId)\":\"([A-Za-z0-9_-]{11})\"")
private val LIVE_MARKS = listOf("\"style\":\"LIVE\"", "BADGE_STYLE_LIVE", "\"liveBadgeText\"")

/** The stream a channel's /live page shows, if it is live now. */
fun liveOnLivePage(page: String): String? {
    if (!(page.contains("\"isLive\":true") || page.contains("isLiveNow") || page.contains("\"liveBroadcastDetails\""))) return null
    val found = VIDEO_ID.find(page) ?: return null
    return found.groupValues[1].ifEmpty { found.groupValues[2] }
}

/** Every stream marked live on a channel's Live tab (/streams), in page order: a vertical
 *  stream is listed there even when /live shows only the main one. */
fun liveOnStreamsTab(page: String): List<String> {
    val marks = STREAM_ID.findAll(page).map { it.range.first to it.groupValues[1] }.toList()
    val found = mutableListOf<String>()
    marks.forEachIndexed { index, (start, video) ->
        val end = marks.getOrNull(index + 1)?.first ?: page.length
        val part = page.substring(start, end)
        if (video !in found && LIVE_MARKS.any { it in part }) found += video
    }
    return found
}

/** The JSON YouTube puts in its chat page (ytInitialData), or null. */
fun initialData(page: String): JsonObject? {
    val at = page.indexOf("ytInitialData")
    if (at < 0) return null
    val start = page.indexOf('{', at)
    if (start < 0) return null
    // The object ends where its braces balance, outside strings
    var depth = 0
    var inString = false
    var i = start
    while (i < page.length) {
        val c = page[i]
        if (inString) {
            if (c == '\\') i++ else if (c == '"') inString = false
        } else when (c) {
            '"' -> inString = true
            '{' -> depth++
            '}' -> if (--depth == 0) return runCatching { Json.parseToJsonElement(page.substring(start, i + 1)) as? JsonObject }.getOrNull()
        }
        i++
    }
    return null
}

private fun JsonElement?.obj(key: String): JsonObject? = (this as? JsonObject)?.get(key) as? JsonObject
private fun JsonElement?.arr(key: String): JsonArray? = (this as? JsonObject)?.get(key) as? JsonArray
private fun JsonElement?.str(key: String): String? = ((this as? JsonObject)?.get(key) as? JsonPrimitive)?.contentOrNull

/** The next continuation and how long to wait for it (ms), or null when chat ended. */
fun nextContinuation(continuations: JsonArray?): Pair<String, Int>? {
    for (entry in continuations.orEmpty()) {
        for (value in (entry as? JsonObject)?.values.orEmpty()) {
            val token = value.str("continuation") ?: continue
            val wait = ((value as JsonObject)["timeoutMs"] as? JsonPrimitive)?.intOrNull ?: 0
            return token to wait
        }
    }
    return null
}

/** The "Live chat" (every message) view, not "Top chat", where the page offers it. */
fun allChatContinuation(renderer: JsonObject): String? =
    renderer.obj("header").obj("liveChatHeaderRenderer").obj("viewSelector").obj("sortFilterSubMenuRenderer")
        .arr("subMenuItems")?.lastOrNull().obj("continuation").obj("reloadContinuationData").str("continuation")

private fun words(runs: JsonArray?): String = buildString {
    for (run in runs.orEmpty()) {
        run.str("text")?.let { append(it); continue }
        val emoji = run.obj("emoji") ?: continue
        val shortcut = emoji.arr("shortcuts")?.firstOrNull()?.let { (it as? JsonPrimitive)?.contentOrNull }
        val custom = (emoji["isCustomEmoji"] as? JsonPrimitive)?.contentOrNull == "true"
        append(if (custom && shortcut != null) shortcut else emoji.str("emojiId") ?: shortcut.orEmpty())
    }
}

/** (id, line) from one of YouTube's chat actions, or null if it isn't a message. */
fun parseYouTubeAction(action: JsonElement): Pair<String, ChatLine>? {
    val item = action.obj("addChatItemAction").obj("item") ?: return null
    val paid = item.obj("liveChatPaidMessageRenderer")
    val renderer = item.obj("liveChatTextMessageRenderer") ?: paid ?: return null
    val name = renderer.obj("authorName").str("simpleText").orEmpty().trimStart('@')
    var text = words(renderer.obj("message").arr("runs"))
    if (paid != null) text = "${renderer.obj("purchaseAmountText").str("simpleText").orEmpty()} $text".trim()
    text = tidy(text)
    val id = renderer.str("id") ?: return null
    if (name.isEmpty() || text.isEmpty()) return null
    return id to ChatLine(name.take(40), text, "", "youtube", paid = paid != null)
}
