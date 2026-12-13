package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.link.ToPc
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** The connection's side (plan 5.23): ids, answers back to their sender, quiet answers. */
class OutboxTest {
    @Test
    fun eachMessageHasItsOwnIdAndItsAnswerComesBack() {
        val link = FakeLink()
        val outbox = outboxOn(link)
        var answered = ""
        assertTrue(outbox.send(ToPc.Mic))
        val first = link.lastId()
        assertTrue(outbox.send(ToPc.Fix("safe")) { answered = it.text("toast").orEmpty() })
        assertNotEquals(first, link.lastId())
        val ack = outbox.ack(link.ack("ok" to true, "toast" to "Fixed"))
        assertEquals("Fixed", answered)
        assertEquals("Fixed", ack?.said)
        assertTrue(ack!!.worked)
    }

    @Test
    fun withoutAPcNothingIsSentAndThePhoneSaysSo() {
        val link = FakeLink().apply { up = false }
        var unreached = 0
        val outbox = outboxOn(link, unreached = { unreached++ })
        assertFalse(outbox.send(ToPc.Mic))
        assertEquals(1, unreached)
        // The desk sign and the answer to a ping fail without a word
        assertFalse(outbox.sendQuietly(ToPc.DeskSign("Free")))
        assertEquals(1, unreached)
    }

    @Test
    fun picturesAnswersNeverShowAndPanicsAlwaysDo() {
        val link = FakeLink()
        val outbox = outboxOn(link)
        outbox.send(ToPc.Picture("program"), quiet = true)
        assertNull(outbox.ack(link.ack("ok" to true)))
        outbox.send(ToPc.Panic())
        assertTrue(outbox.ack(link.ack("ok" to true))!!.safety)
        outbox.send(ToPc.Press("d", "k"))
        assertTrue(outbox.ack(link.ack("ok" to true))!!.tap)
    }

    @Test
    fun aNewLinkNeverAnswersTheOldOnesMessages() {
        val link = FakeLink()
        val outbox = outboxOn(link)
        var answered = false
        outbox.send(ToPc.Undo) { answered = true }
        val old = link.ack("ok" to true)
        outbox.linkGone()
        outbox.ack(old)
        assertFalse(answered)
    }
}
