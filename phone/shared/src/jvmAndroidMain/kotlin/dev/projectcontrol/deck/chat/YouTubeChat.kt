// Follows a YouTube channel or stream: looks for the live stream on its public pages, then
// reads its live chat as YouTube's own chat page does, until the stream ends.
package dev.projectcontrol.deck.chat

import java.util.concurrent.TimeUnit
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

/** YouTube sends a near-empty page to a short browser name: say what a real browser says. */
private const val BROWSER = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"
private const val LOOK_AGAIN_MS = 30_000L
private const val FALLBACK_VERSION = "2.20240101.00.00"

class YouTubeChat(
    private val target: YouTubeTarget,
    private val onLine: (ChatLine) -> Unit,
    private val base: String = YOUTUBE,
    /** A plain-words note when YouTube's pages no longer read as expected; null once chat flows. */
    private val onTrouble: (String?) -> Unit = {},
    private val lookAgainMs: Long = LOOK_AGAIN_MS,
) {
    private val client = OkHttpClient.Builder().callTimeout(15, TimeUnit.SECONDS).build()
    private val work = chatWork()
    private val seen = ArrayDeque<String>()

    fun start() {
        work.launch {
            while (isActive) {
                val video = when (target) {
                    is YouTubeTarget.Video -> target.id
                    is YouTubeTarget.Channel -> findLive(target.livePage)
                }
                if (video != null) runCatching { follow(video) }
                delay(lookAgainMs)
            }
        }
    }

    fun stop() {
        work.cancel()
        client.dispatcher.executorService.shutdown()
    }

    private fun get(url: String): String? = runCatching {
        client.newCall(Request.Builder().url(url).header("User-Agent", BROWSER).header("Accept-Language", "en").build())
            .execute().use { if (it.isSuccessful) it.body?.string() else null }
    }.getOrNull()

    private fun findLive(livePage: String): String? {
        get(livePage)?.let(::liveOnLivePage)?.let { return it }
        return get(livePage.removeSuffix("live") + "streams")?.let(::liveOnStreamsTab)?.firstOrNull()
    }

    private fun take(actions: JsonArray?) {
        for (action in actions.orEmpty()) {
            val (id, line) = parseYouTubeAction(action) ?: continue
            if (id in seen) continue
            seen.addLast(id)
            if (seen.size > 500) seen.removeFirst()
            onTrouble(null)
            onLine(line)
        }
    }

    /** Read one stream's chat until it ends or something breaks. */
    private suspend fun follow(video: String) {
        val page = get("$base/live_chat?is_popout=1&v=$video") ?: return
        val key = Regex("\"INNERTUBE_API_KEY\":\"([^\"]+)\"").find(page)?.groupValues?.get(1)
        val version = Regex("\"INNERTUBE_CLIENT_VERSION\":\"([^\"]+)\"").find(page)?.groupValues?.get(1) ?: FALLBACK_VERSION
        // The chat page came, but not as YouTube used to send it: say so (plan 5.25)
        val renderer = (initialData(page)?.get("contents") as? JsonObject)?.get("liveChatRenderer") as? JsonObject
            ?: return onTrouble(YOUTUBE_CHANGED)
        take(renderer["actions"] as? JsonArray)
        var continuation = allChatContinuation(renderer) ?: nextContinuation(renderer["continuations"] as? JsonArray)?.first
            ?: return onTrouble(YOUTUBE_CHANGED)
        val address = "$base/youtubei/v1/live_chat/get_live_chat?prettyPrint=false" + (key?.let { "&key=$it" } ?: "")
        while (work.isActive) {
            val body = buildJsonObject {
                putJsonObject("context") { putJsonObject("client") { put("clientName", "WEB"); put("clientVersion", version); put("hl", "en") } }
                put("continuation", continuation)
            }.toString().toRequestBody("application/json".toMediaType())
            val text = client.newCall(Request.Builder().url(address).header("User-Agent", BROWSER).post(body).build())
                .execute().use { if (it.isSuccessful) it.body?.string() else null } ?: return
            val live = ((Json.parseToJsonElement(text) as? JsonObject)?.get("continuationContents") as? JsonObject)
                ?.get("liveChatContinuation") as? JsonObject ?: return
            take(live["actions"] as? JsonArray)
            val (next, wait) = nextContinuation(live["continuations"] as? JsonArray) ?: return
            continuation = next
            delay((if (wait > 0) wait else 2000).toLong().coerceIn(1000, 10_000))
        }
    }
}
