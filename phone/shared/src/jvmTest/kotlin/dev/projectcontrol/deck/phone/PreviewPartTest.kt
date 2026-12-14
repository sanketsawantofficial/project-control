package dev.projectcontrol.deck.phone

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** Preview's pictures and live numbers (plan 5.23): asked for only while shown. */
class PreviewPartTest {
    private val pace = FakePace()
    private val link = FakeLink()
    private var shown = true
    private val part = PreviewPart(outboxOn(link), pace, { null }, { null }, { shown }, { true })

    @Test
    fun anOpenPreviewAsksForAPictureAndAClosedOneStops() {
        part.openPreview(true)
        pace.advance(1)
        assertEquals(listOf("picture"), link.types())
        assertEquals("program", link.last().text("which"))
        part.openPreview(false)
        pace.advance(20_000)
        assertEquals(1, link.sent.size)
    }

    @Test
    fun numbersComeOnlyWhileTheWindowShowsThem() {
        shown = false
        part.wantNumbers(true)
        pace.advance(5000)
        assertEquals(emptyList(), link.types())
        shown = true
        part.windowOpened()
        pace.advance(1)
        assertEquals(listOf("numbers"), link.types())
        val outbox = Outbox().also { it.link = link.send }
        val numbers = PreviewPart(outbox, pace, { null }, { null }, { true }, { true })
        numbers.wantNumbers(true)
        pace.advance(1)
        outbox.ack(link.ack("numbers" to JsonObject(mapOf("viewers" to JsonPrimitive(12)))))
        assertEquals(JsonPrimitive(12), numbers.numbers?.get("viewers"))
        numbers.wantNumbers(false)
        assertNull(numbers.numbers)
    }
}
