// The phone's connection against the real PC link (pc/link, via the stand-in PC), over
// real TLS on this computer: pairing with the QR ticket, signing in again with the
// secret, the deck arriving, Panic answered, and a wrong certificate refused.
package dev.projectcontrol.deck.link

import java.io.File
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

class ConnectionTest {
    private lateinit var pc: Process
    private var port = 0
    private lateinit var fingerprint: String
    private lateinit var ticket: String

    @BeforeTest
    fun startThePc() {
        val path = System.getProperty("deck.standInPc") ?: error("run me with Gradle")
        check(File(path).canExecute()) { "Build the stand-in PC first: cd pc && cargo build -p deck-link --example stand_in_pc" }
        pc = ProcessBuilder(path).redirectError(ProcessBuilder.Redirect.INHERIT).start()
        val first = Json.parseToJsonElement(pc.inputStream.bufferedReader().readLine()).jsonObject
        port = first.getValue("port").jsonPrimitive.content.toInt()
        fingerprint = first.getValue("fingerprint").jsonPrimitive.content
        ticket = first.getValue("ticket").jsonPrimitive.content
    }

    @AfterTest
    fun stopThePc() {
        pc.outputStream.close()
        pc.waitFor(5, TimeUnit.SECONDS)
        pc.destroy()
    }

    private fun connect(start: Start, print: String = fingerprint, hosts: List<String> = listOf("127.0.0.1")): Pair<Connection, LinkedBlockingQueue<LinkUpdate>> {
        val heard = LinkedBlockingQueue<LinkUpdate>()
        val connection = Connection(hosts, port, print, start) { heard.put(it) }
        connection.open()
        return connection to heard
    }

    private fun LinkedBlockingQueue<LinkUpdate>.next(): LinkUpdate =
        poll(10, TimeUnit.SECONDS) ?: error("nothing heard from the PC in 10 seconds")

    private inline fun <reified T> LinkedBlockingQueue<LinkUpdate>.until(): T {
        repeat(10) {
            val update = next()
            if (update is LinkUpdate.Heard && update.event is T) return update.event as T
            if (update is LinkUpdate.Down) error("down: ${update.reason}")
        }
        error("never heard ${T::class.simpleName}")
    }

    @Test
    fun aPhonePairsWithTheQrTicketThenSignsInAgainWithItsSecret() {
        val (first, heard) = connect(Start.WithTicket(ticket, "Asus ZenFone"))
        val paired = heard.until<Event.Paired>().pairing
        assertEquals(fingerprint, paired.fingerprint)
        assertEquals("Stand-in PC", paired.pcName)
        val deck = heard.until<Event.FromPc>().message
        assertEquals("deck", deck.getValue("type").jsonPrimitive.content)
        first.close()

        val (again, heardAgain) = connect(Start.SignIn(paired))
        assertEquals(Event.SignedIn("Stand-in PC"), heardAgain.until<Event.SignedIn>())
        heardAgain.until<Event.FromPc>() // its deck
        assertTrue(again.send(buildJsonObject { put("type", "panic"); put("id", "1") }))
        val ack = heardAgain.until<Event.FromPc>().message
        assertEquals("ack", ack.getValue("type").jsonPrimitive.content)
        again.close()
    }

    /** Hand test, 23 Dec: a used code said "The PC app closed" with the app open. */
    @Test
    fun aUsedCodeSaysSoAndNothingAfterIt() {
        val (first, heard) = connect(Start.WithTicket(ticket, "Asus ZenFone"))
        heard.until<Event.Paired>()
        first.close()
        val (second, heardSecond) = connect(Start.WithTicket(ticket, "Pixel 8"))
        val refusal = heardSecond.until<Event.Refused>().refusal
        assertEquals("ticket", refusal.kind)
        assertTrue(refusal.text.startsWith("That QR code has been used"), refusal.text)
        assertEquals(null, heardSecond.poll(2, TimeUnit.SECONDS), "the close after it said something else")
        second.close()
    }

    /** Hand test of beta.11: the network's list gave the PC's IPv6 address, and the app closed. */
    @Test
    fun anAddressThatIsntOneIsSkipped() {
        val (link, heard) = connect(Start.WithTicket(ticket, "Pixel 8"), hosts = listOf("fe80::7e1e:52ff:feb9:b0f6%wlan0", "127.0.0.1"))
        heard.until<Event.Paired>()
        assertEquals("127.0.0.1", link.answered, "the one to try first next time")
        link.close()
        val (none, nothing) = connect(Start.WithTicket(ticket, "Pixel 8"), hosts = listOf("fe80::1%wlan0"))
        val down = nothing.next()
        assertTrue(down is LinkUpdate.Down && down.reason.startsWith("Can't reach the PC"), "$down")
        none.close()
    }

    @Test
    fun anotherCertificateIsRefused() {
        val stranger = encode64(ByteArray(32))
        val (connection, heard) = connect(Start.WithTicket(ticket, "Phone"), print = stranger)
        val update = heard.next()
        assertTrue(update is LinkUpdate.Down && update.reason == NOT_YOUR_PC, "$update")
        connection.close()
    }
}
