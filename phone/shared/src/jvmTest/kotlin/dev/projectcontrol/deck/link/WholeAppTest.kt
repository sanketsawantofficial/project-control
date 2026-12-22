// Both apps together, as on the first evening: the phone's own link reads the QR code's
// link, pairs with the real PC engine (pc/app/examples/whole_pc.rs), gets the deck, puts a
// scene on air, runs Panic and undoes it, and each time hears it from OBS. GitHub's Checks
// run it on real OBS; without DECK_WHOLE_PC it says so and passes, since the PC app takes
// minutes to build.
package dev.projectcontrol.deck.link

import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject

class WholeAppTest {
    private fun JsonObject.text(name: String): String? = (this[name] as? JsonPrimitive)?.contentOrNull

    @Test
    fun aPhonePairsAndRunsObsThroughThePc() {
        val path = System.getenv("DECK_WHOLE_PC")
        if (path.isNullOrEmpty()) {
            println("Not run: set DECK_WHOLE_PC to pc/target/debug/examples/whole_pc")
            return
        }
        val pc = ProcessBuilder(path).redirectError(ProcessBuilder.Redirect.INHERIT).start()
        try {
            walk(Json.parseToJsonElement(pc.inputStream.bufferedReader().readLine()).jsonObject)
        } finally {
            pc.outputStream.close()
            if (!pc.waitFor(10, TimeUnit.SECONDS)) pc.destroy()
        }
    }

    private fun walk(said: JsonObject) {
        val invite = assertNotNull(readInvite(said.text("link")!!), "the QR code's link reads")
        val heard = LinkedBlockingQueue<LinkUpdate>()
        // This computer may have no home network address, so 127.0.0.1 is tried first
        val phone = Connection(listOf("127.0.0.1") + invite.hosts, invite.port, invite.fingerprint, Start.WithTicket(invite.ticket, "Test phone")) { heard.put(it) }
        phone.open()

        /** What the PC sends next that `wanted` takes. */
        fun until(what: String, wanted: (Event) -> Boolean): Event {
            val end = System.nanoTime() + TimeUnit.SECONDS.toNanos(20)
            while (true) {
                val left = end - System.nanoTime()
                val update = (if (left > 0) heard.poll(left, TimeUnit.NANOSECONDS) else null) ?: error("waited 20 s for $what")
                if (update is LinkUpdate.Down) error("the link went down waiting for $what: ${update.reason}")
                if (update is LinkUpdate.Heard && wanted(update.event)) return update.event
            }
        }
        fun message(what: String, wanted: (JsonObject) -> Boolean): JsonObject =
            (until(what) { it is Event.FromPc && wanted(it.message) } as Event.FromPc).message
        fun scene(name: String) = message("OBS to say $name is on") { it.text("type") == "state" && it.text("scene") == name }
        fun send(id: String, message: ToPc) =
            assertTrue(phone.send(JsonObject(message.json() + ("id" to JsonPrimitive(id)))), "the phone sends ${message.type}")

        until("the pairing") { it is Event.Paired }
        val deck = assertNotNull(readDeck(message("the deck") { it.text("type") == "deck" }), "the phone reads the PC's deck")
        assertEquals(listOf("Gameplay", "BRB"), deck.pages.single().keys.map { it.label })
        assertTrue(deck.hasPanic)

        // BRB first, so Gameplay is a change whichever scene OBS opened on
        val (gameplay, brb) = deck.pages.single().keys
        send("1", ToPc.Press(deck.id, brb.id))
        scene("BRB")
        send("2", ToPc.Press(deck.id, gameplay.id))
        scene("Gameplay")
        // Five times over, each the moment the scene is on: OBS is still ending its fade then,
        // and once stopped showing scene changes (plan 6.110)
        repeat(5) { round ->
            send("panic $round", ToPc.Panic())
            scene("BRB")
            send("undo $round", ToPc.Undo)
            scene("Gameplay")
        }
        phone.close()
    }
}
