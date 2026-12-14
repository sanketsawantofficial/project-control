package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.model.PhoneJob
import dev.projectcontrol.deck.ui.Effects
import dev.projectcontrol.deck.ui.KeySize
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** This phone's own choices (plan 5.23): kept on the phone, and the jobs the PC gives it. */
class ChoicesTest {
    private val keep = MemoryKeep()
    private val link = FakeLink()
    private val outbox = outboxOn(link)
    private var effectsSent = 0
    private val choices = Choices(keep, outbox, "Pixel 8") { effectsSent++ }

    @Test
    fun choicesAreKeptOnThePhone() {
        choices.chooseKeySize(KeySize.Large)
        choices.chooseTextSize(500)
        choices.chooseEffects(Effects.entries.last())
        assertEquals("Large", keep.keySize)
        assertEquals(200, keep.textSize)
        assertEquals(1, effectsSent)
        // A later start reads them back
        assertEquals(KeySize.Large, Choices(keep, outbox, "Pixel 8").keySize)
    }

    @Test
    fun thePcsJobShowsAsIfPickedHere() {
        choices.takeJob(PhoneJob.Tally("Camera"))
        assertEquals("Camera", choices.tallyScene)
        assertNull(choices.jobScreen)
        choices.takeJob(PhoneJob.Clock)
        assertEquals("clock", choices.jobScreen)
        assertNull(choices.tallyScene)
        choices.takeJob(PhoneJob.Chat)
        assertEquals(true, choices.jobChat)
    }

    @Test
    fun aNewNameShowsOnlyOnceThePcKeptIt() {
        assertEquals("Pixel 8", choices.phoneLabel)
        choices.rename("  Desk phone  ")
        assertEquals("Desk phone", link.last().text("name"))
        assertEquals("Pixel 8", choices.phoneLabel)
        outbox.ack(link.ack("ok" to true, "name" to "Desk phone"))
        assertEquals("Desk phone", choices.phoneLabel)
        assertEquals("Desk phone", keep.phoneLabel)
    }

    @Test
    fun healthSaysLightOnlyWhenAutoPickedIt() {
        val slow = JsonObject(mapOf("battery" to JsonPrimitive(50), "weak" to JsonPrimitive("true")))
        val health = choices.health(slow)
        assertEquals("health", health.type)
        assertEquals(null, health.json()["weak"])
        assertEquals(JsonPrimitive(50), health.json()["battery"])
        assertTrue(health.light)
    }

    @Test
    fun theTourEndsOnceAndStaysEnded() {
        choices.tourSkip()
        assertNull(choices.tourStep)
        assertTrue(keep.tourDone)
        assertNull(Choices(keep, outbox, "Pixel 8").tourStep)
    }
}
