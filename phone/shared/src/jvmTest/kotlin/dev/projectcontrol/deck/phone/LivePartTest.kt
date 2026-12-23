package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.ui.GoLive
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** Going live and Panic on the phone (plan 5.23). */
class LivePartTest {
    private val pace = FakePace()
    private val link = FakeLink()
    private val keep = MemoryKeep()
    private val part = LivePart(outboxOn(link), pace, keep)

    @Test
    fun theCountdownAsksObsOnlyAtZeroAndCancelTakesNothingBack() {
        part.chooseCountdown(3)
        assertEquals(3, keep.countdown)
        part.goLiveAnyway()
        assertEquals(GoLive.Counting(3), part.goLive)
        pace.advance(2000)
        assertEquals(GoLive.Counting(1), part.goLive)
        assertEquals(emptyList(), link.types())
        part.cancelCountdown()
        pace.advance(5000)
        assertEquals(GoLive.Checking, part.goLive)
        assertEquals(emptyList(), link.types())
        part.goLiveAnyway()
        pace.advance(3000)
        assertEquals(GoLive.Starting, part.goLive)
        assertEquals(listOf("go_live"), link.types())
    }

    @Test
    fun goingLiveSaysSoWhenObsTakesLong() {
        part.goLiveAnyway()
        assertEquals(GoLive.Starting, part.goLive)
        pace.advance(START_WAIT_MS)
        assertEquals(GoLive.Slow, part.goLive)
        part.heardState(JsonObject(mapOf("live" to JsonPrimitive(true), "obs" to JsonPrimitive("connected"))))
        assertFalse(part.checkOpen)
        assertEquals(GoLive.Checking, part.goLive)
    }

    @Test
    fun theCheckOpensWithWhatStillStandsAndClosesOnceOnAir() {
        val ack = Json.parseToJsonElement(
            """{"type":"ack","check":[{"id":"obs","ok":"true","words":"OBS is open"},{"id":"mic","ok":"false","words":"Your mic is muted","fix":"unmute","fixWords":"Unmute"}],"passed":["OBS is open"]}""",
        ).jsonObject
        part.heardCheck(ack)
        assertTrue(part.checkOpen)
        assertEquals(listOf("mic"), part.check.map { it.id })
        assertEquals(listOf("OBS is open"), part.passed)
        part.goLiveAnyway()
        part.heardState(JsonObject(mapOf("live" to JsonPrimitive(true), "obs" to JsonPrimitive("connected"))))
        assertFalse(part.checkOpen)
    }

    @Test
    fun panicsSheetShowsWhatItHidAndBringsBackOne() {
        part.panicTapped()
        assertTrue(part.panicOpen)
        assertNull(part.panicItems)
        val items = JsonArray(
            listOf(
                JsonObject(mapOf("item" to JsonPrimitive(1), "words" to JsonPrimitive("Mic muted"), "ok" to JsonPrimitive(true))),
            ),
        )
        val outbox = Outbox().also { it.link = link.send }
        val live = LivePart(outbox, pace, keep)
        live.panic()
        outbox.ack(link.ack("ok" to true, "items" to items))
        assertEquals(1, live.panicItems?.size)
        live.bringBack(1)
        outbox.ack(link.ack("ok" to true))
        assertTrue(live.panicItems!!.single().back)
        live.linkGone()
        assertFalse(live.panicOpen)
    }

    @Test
    fun panicThatCantBeSentSaysSoAndTriesAgain() {
        // Final design, After Panic: "Panic didn't reach the PC" in red, with a retry
        var up = false
        val outbox = Outbox().also { it.link = { up } }
        val live = LivePart(outbox, pace, keep)
        live.panic()
        assertTrue(live.panicOpen)
        assertTrue(live.panicUnreached)
        up = true
        live.panicResend()
        assertFalse(live.panicUnreached)
        // Sent, then the link went before any answer: not reached either
        live.linkGone()
        assertTrue(live.panicOpen)
        assertTrue(live.panicUnreached)
        live.closePanic()
        assertFalse(live.panicOpen)
    }

    @Test
    fun whatPanicStillHidesStaysOnTheDeckUntilItIsBack() {
        val items = JsonArray(
            listOf(
                JsonObject(mapOf("item" to JsonPrimitive(1), "words" to JsonPrimitive("Mic muted"), "ok" to JsonPrimitive(true))),
                JsonObject(mapOf("item" to JsonPrimitive(2), "words" to JsonPrimitive("Camera off"), "ok" to JsonPrimitive(true))),
                JsonObject(mapOf("item" to JsonPrimitive(3), "words" to JsonPrimitive("Scene changed"), "ok" to JsonPrimitive(false))),
            ),
        )
        val outbox = Outbox().also { it.link = link.send }
        val live = LivePart(outbox, pace, keep)
        live.panic()
        outbox.ack(link.ack("ok" to true, "items" to items))
        live.bringBack(1)
        outbox.ack(link.ack("ok" to true))
        live.closePanic()
        // Only what did hide and isn't back: the camera, not the mic, not the failed scene
        assertEquals(listOf(2), live.stillHidden.map { it.item })
        // Show opens the sheet again with it; Bring back there clears the strip
        live.reopenPanic()
        assertTrue(live.panicOpen)
        assertEquals(listOf(2), live.panicItems?.map { it.item })
        live.bringBack(2)
        outbox.ack(link.ack("ok" to true))
        assertEquals(emptyList(), live.stillHidden)
        live.closePanic()
        assertEquals(emptyList(), live.stillHidden)
        // A new Panic starts fresh, and a lost link clears the strip: it can't bring anything back
        live.panic()
        outbox.ack(link.ack("ok" to true, "items" to items))
        live.closePanic()
        assertEquals(listOf(1, 2), live.stillHidden.map { it.item })
        live.linkGone()
        assertEquals(emptyList(), live.stillHidden)
    }

    /** Beta.10's fixes tried on Android: after Undo on the PC the phone still said Hidden. */
    @Test
    fun undoOnThePcClosesThePhonesSheet() {
        val items = JsonArray(listOf(JsonObject(mapOf("item" to JsonPrimitive(1), "words" to JsonPrimitive("Cut to BRB"), "ok" to JsonPrimitive(true)))))
        fun undo(can: Boolean) = JsonObject(mapOf("canUndo" to JsonPrimitive(can)))
        val outbox = Outbox().also { it.link = link.send }
        val live = LivePart(outbox, pace, keep)
        live.heardState(undo(false))
        live.panic()
        outbox.ack(link.ack("ok" to true, "items" to items))
        live.heardState(undo(false))
        assertTrue(live.panicOpen, "a state from before Panic closed its sheet")
        live.heardState(undo(true))
        assertTrue(live.panicOpen)
        live.heardState(undo(false))
        assertFalse(live.panicOpen)
        assertEquals(emptyList(), live.stillHidden)
    }

    @Test
    fun undoAllClearsWhatPanicStillHides() {
        val items = JsonArray(listOf(JsonObject(mapOf("item" to JsonPrimitive(1), "words" to JsonPrimitive("Mic muted"), "ok" to JsonPrimitive(true)))))
        val outbox = Outbox().also { it.link = link.send }
        val live = LivePart(outbox, pace, keep)
        live.panic()
        outbox.ack(link.ack("ok" to true, "items" to items))
        live.closePanic()
        assertEquals(1, live.stillHidden.size)
        live.reopenPanic()
        live.undoAll()
        outbox.ack(link.ack("ok" to true))
        assertFalse(live.panicOpen)
        assertEquals(emptyList(), live.stillHidden)
    }

    @Test
    fun theMicTestSaysWhatThePcHeardAndClosesWithTheCheck() {
        val outbox = Outbox().also { it.link = link.send }
        val live = LivePart(outbox, pace, keep)
        live.testMic()
        assertEquals(dev.projectcontrol.deck.ui.MicTest.Listening, live.micTest)
        assertEquals("mic_test", link.types().last())
        live.testMic() // a second tap while it listens sends nothing more
        assertEquals(1, link.types().count { it == "mic_test" })
        outbox.ack(link.ack("ok" to true, "toast" to "Your mic works and you sound good."))
        assertEquals(dev.projectcontrol.deck.ui.MicTest.Heard(true, "Your mic works and you sound good."), live.micTest)
        live.closeCheck()
        assertNull(live.micTest)
    }

    @Test
    fun panicAsksFirstOnlyWhenThePcSaysSo() {
        part.panicAskFirst = true
        part.panicTapped()
        assertTrue(part.askingPanic)
        assertEquals(emptyList(), link.types())
    }
}
