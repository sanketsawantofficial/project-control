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
        // Older channel links and a bare channel id, as YouTube Studio shows it (13 Dec: a
        // friend's chat stayed on "Waiting for chat" when the phone couldn't read the link)
        val id = "UCabcdefghijklmnopqrstuv"
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/channel/$id/live"), youtubeTarget("https://www.youtube.com/channel/$id"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/channel/$id/live"), youtubeTarget("youtube.com/channel/$id/featured"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/channel/$id/live"), youtubeTarget(id))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/c/RiyaPlays/live"), youtubeTarget("https://youtube.com/c/RiyaPlays"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/user/riya/live"), youtubeTarget("youtube.com/user/riya"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/@RiyaPlays/live"), youtubeTarget("Riya Plays"))
        assertEquals(YouTubeTarget.Channel("$YOUTUBE/@riya/live"), youtubeTarget("https://m.youtube.com/@riya"))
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
        assertEquals(7L, kickChannelId("""{"id":7,"slug":"riya","chatroom":{"id":42}}"""))
        // Kick moved its chat to a new key on 13 Dec: the phone asks Kick for the current one
        val answer = """{"data":{"connections":[{"credentials":{"app_key":"34bf7a0ff419a2a775b9","cluster":"us2"},"provider":"pusher"}],"mode":"websocket"},"message":"success"}"""
        assertEquals("34bf7a0ff419a2a775b9" to "us2", kickPusher(answer))
        assertEquals("wss://ws-us2.pusher.com/app/34bf7a0ff419a2a775b9?protocol=7&client=js&version=8.4.0&flash=false", kickSocket("34bf7a0ff419a2a775b9", "us2"))
        assertEquals(KICK_SOCKET, kickSocket())
        // Only the new kind of server on offer, or nonsense: none, so the known key is used
        assertNull(kickPusher("""{"data":{"connections":[{"credentials":{"url":"wss://x"},"provider":"centrifugo"}]}}"""))
        assertNull(kickPusher("""{"data":{"connections":[{"credentials":{"app_key":"bad key!","cluster":"us2"},"provider":"pusher"}]}}"""))
        assertNull(kickPusher("not json"))
        kotlin.test.assertTrue("\"pusher\"" in kickRealtimeAsk("id-1") && "centrifugo" !in kickRealtimeAsk("id-1"))
        val raw = """{"content":"gg [emote:37226:KEKW]","sender":{"username":"bob","identity":{"color":"#FF0000"}}}"""
        assertEquals(ChatLine("bob", "gg :KEKW:", "#FF0000", "kick"), parseKick(raw))
        assertNull(parseKick("""{"content":"x"}"""))
    }
}
