package dev.projectcontrol.deck.chat

import com.sun.net.httpserver.HttpServer
import java.io.File
import java.net.InetSocketAddress
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** Plan 5.25: chat on coroutines, and a plain message when a source stops working. */
class ChatTroubleTest {
    @Test
    fun noChatCodeSleepsAThread() {
        val files = listOf(File("src/jvmAndroidMain/kotlin/dev/projectcontrol/deck/chat"), File("src/commonMain/kotlin/dev/projectcontrol/deck/chat"))
            .flatMap { it.listFiles().orEmpty().filter { file -> file.extension == "kt" } }
        assertTrue(files.size >= 6, "the chat code wasn't found")
        for (file in files) {
            val text = file.readText()
            assertTrue("Thread.sleep" !in text && "Thread(" !in text, "${file.name} still runs a thread of its own: use the reader's coroutines")
        }
    }

    @Test
    fun aBrokenYouTubePageSaysSoWithin30Seconds() {
        // A stand-in YouTube whose chat page no longer holds the chat, as when the site changes
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            val page = "<html><body>A new look, and no chat data where it used to be</body></html>".toByteArray()
            exchange.sendResponseHeaders(200, page.size.toLong())
            exchange.responseBody.use { it.write(page) }
        }
        server.start()
        val said = CountDownLatch(1)
        var note: String? = null
        val reader = YouTubeChat(
            YouTubeTarget.Video("dQw4w9WgXcQ"), {}, base = "http://127.0.0.1:${server.address.port}",
            onTrouble = { if (it != null) { note = it; said.countDown() } },
        )
        try {
            reader.start()
            assertTrue(said.await(30, TimeUnit.SECONDS), "no message within 30 s of a broken page")
            assertEquals(YOUTUBE_CHANGED, note)
        } finally {
            reader.stop()
            server.stop(0)
        }
    }

    @Test
    fun stoppingEndsTheWaitAtOnce() {
        // Before coroutines a stopped reader slept on for up to 30 s; now it ends mid-wait
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        val asked = java.util.concurrent.atomic.AtomicInteger()
        server.createContext("/") { exchange ->
            asked.incrementAndGet()
            exchange.sendResponseHeaders(404, -1)
            exchange.close()
        }
        server.start()
        val reader = YouTubeChat(YouTubeTarget.Video("dQw4w9WgXcQ"), {}, base = "http://127.0.0.1:${server.address.port}", lookAgainMs = 200)
        try {
            reader.start()
            Thread.sleep(1000)
            assertTrue(asked.get() > 0, "the reader never asked")
            reader.stop()
            Thread.sleep(300) // a request already on its way may still land
            val before = asked.get()
            Thread.sleep(1000)
            assertEquals(before, asked.get(), "the reader kept asking after it stopped")
        } finally {
            server.stop(0)
        }
    }

    @Test
    fun troubleReadsInAFixedOrder() {
        assertEquals(listOf(TWITCH_UNREACHABLE, KICK_CHANGED), troubleLines(mapOf("kick" to KICK_CHANGED, "twitch" to TWITCH_UNREACHABLE)))
        assertEquals(emptyList(), troubleLines(emptyMap()))
    }
}
