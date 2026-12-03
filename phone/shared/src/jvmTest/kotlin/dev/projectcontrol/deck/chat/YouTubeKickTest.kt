package dev.projectcontrol.deck.chat

import kotlinx.serialization.json.Json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class YouTubeKickTest {
    @Test
    fun youtubeLinksAndHandlesAreUnderstood() {
        assertEquals(YouTubeTarget.Video("dQw4w9WgXcQ"), youtubeTarget("https://www.youtube.com/watch?v=dQw4w9WgXcQ"))
        assertEquals(YouTubeTarget.Video("dQw4w9WgXcQ"), youtubeTarget("youtu.be/dQw4w9WgXcQ"))
        assertEquals(YouTubeTarget.Video("dQw4w9WgXcQ"), youtubeTarget("https://youtube.com/live/dQw4w9WgXcQ"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/@riya.plays/live"), youtubeTarget("@riya.plays"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/@riya/live"), youtubeTarget("https://www.youtube.com/@riya/streams"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/@riya/live"), youtubeTarget("riya"))
        assertNull(youtubeTarget(""))
        assertNull(youtubeTarget("https://example.com/watch?v=dQw4w9WgXcQ"))
    }

    @Test
    fun aLivePageGivesItsStream() {
        assertEquals("dQw4w9WgXcQ", liveOnLivePage("""{"videoId":"dQw4w9WgXcQ","isLive":true}"""))
        assertNull(liveOnLivePage("""{"videoId":"dQw4w9WgXcQ"}"""))
    }

    @Test
    fun aYouTubeMessageIsReadAsPlainText() {
        val action = Json.parseToJsonElement(
            """{"addChatItemAction":{"item":{"liveChatTextMessageRenderer":{"id":"m1",
            "authorName":{"simpleText":"@Riya"},"message":{"runs":[{"text":"hi  <b>"},{"emoji":{"emojiId":"👋"}}]}}}}}""",
        )
        assertEquals("m1" to ChatLine("Riya", "hi <b>👋", "", "youtube"), parseYouTubeAction(action))
        assertNull(parseYouTubeAction(Json.parseToJsonElement("""{"markChatItemAsDeletedAction":{}}""")))
    }

    @Test
    fun kickNamesAndMessages() {
        assertEquals("riya_k", kickChannel("https://kick.com/Riya_K?x=1"))
        assertEquals("riya_k", kickChannel("@Riya_K"))
        assertNull(kickChannel("no spaces allowed"))
        assertEquals(42L, kickRoom("""{"slug":"riya","chatroom":{"id":42}}"""))
        assertNull(kickRoom("{}"))
        val raw = """{"content":"gg [emote:37226:KEKW]","sender":{"username":"bob","identity":{"color":"#FF0000"}}}"""
        assertEquals(ChatLine("bob", "gg :KEKW:", "#FF0000", "kick"), parseKick(raw))
        assertNull(parseKick("""{"content":"x"}"""))
    }
}
