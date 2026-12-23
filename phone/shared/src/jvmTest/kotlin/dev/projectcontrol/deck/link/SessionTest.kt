// The phone's conversation with the PC, message by message, as pc/link's server and its
// stand-in phone (pc/link/src/phone.rs) have it.
package dev.projectcontrol.deck.link

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

class SessionTest {
    private val fingerprint = "JTA7RlFcZ3J9iJOeqbS_ytXg6_YBDBciLThDTllkb3o"
    private val challenge = "DRgjLjlET1plcHuGkZynsg"
    private fun pc(type: String, fill: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit = {}): JsonObject =
        buildJsonObject { put("type", type); fill() }
    private fun hello() = pc("hello") { put("v", 2); put("pc", "Streaming PC"); put("challenge", challenge) }
    private fun sent(events: List<Event>) = events.filterIsInstance<Event.Send>().single().message
    private fun JsonObject.text(name: String) = getValue(name).jsonPrimitive.content

    @Test
    fun aPairedPhoneSignsInWithItsProof() {
        val pairing = Pairing("phone-1", "097p9P8KFSArNkFMV2JteIOOmaSvusXQ2-bx_AcSHSg", "Streaming PC", fingerprint)
        val session = Session(Start.SignIn(pairing), fingerprint)
        val auth = sent(session.hear(hello()))
        assertEquals("auth", auth.text("type"))
        assertEquals("phone-1", auth.text("phone"))
        assertEquals(signInProof(pairing.secret, challenge, fingerprint), auth.text("proof"))
        val welcome = session.hear(pc("welcome") { put("v", 2); put("phone", "phone-1"); put("name", "Asus ZenFone") })
        assertEquals(listOf<Event>(Event.SignedIn("Streaming PC")), welcome)
        assertTrue(session.signedIn)
        val state = pc("state") { put("obs", "connected") }
        assertEquals(listOf<Event>(Event.FromPc(state)), session.hear(state))
    }

    @Test
    fun theQrCodesTicketPairsThePhone() {
        val session = Session(Start.WithTicket("X2p1gIuWoay3ws3Y4-75BA", "Asus ZenFone"), fingerprint)
        val pair = sent(session.hear(hello()))
        assertEquals("pair", pair.text("type"))
        assertEquals("X2p1gIuWoay3ws3Y4-75BA", pair.text("ticket"))
        assertEquals("Asus ZenFone", pair.text("name"))
        val events = session.hear(pc("paired") { put("phone", "p7"); put("secret", "s3cr3t"); put("name", "Asus ZenFone") })
        assertEquals(Event.Paired(Pairing("p7", "s3cr3t", "Streaming PC", fingerprint)), events[0])
        assertTrue(session.signedIn)
    }

    @Test
    fun pairingByNumbersCommitsFirstThenShowsTheSameCode() {
        val phoneNonce = decode64("X2p1gIuWoay3ws3Y4-75BA")
        val session = Session(Start.WithNumbers("Old tablet", phoneNonce), fingerprint)
        val start = sent(session.hear(hello()))
        assertEquals("pair_start", start.text("type"))
        assertEquals(pairCommit(phoneNonce), start.text("commit"), "the commit goes before the PC's nonce is seen")
        val events = session.hear(pc("pair_nonce") { put("nonce", "maSvusXQ2-bx_AcSHSgzPg") })
        assertEquals(Event.Code("944903"), events[0], "the spec's worked example")
        assertEquals("X2p1gIuWoay3ws3Y4-75BA", sent(events).text("nonce"))
    }

    @Test
    fun refusalsSayWhatToDo() {
        val session = Session(Start.WithTicket("t", "Phone"), fingerprint)
        val refused = session.hear(pc("refused") { put("kind", "unknown_phone"); put("text", "Pair again") })
        val refusal = (refused.single() as Event.Refused).refusal
        assertTrue(refusal.pairAgain)
        assertTrue(Refusal("too_fast", "").keepsLink)
        // A used code can't be tried again: only a new one helps
        for (kind in listOf("ticket", "declined", "timeout")) assertEquals(false, Refusal(kind, "").canRetry, kind)
        val newer = Session(Start.WithTicket("t", "Phone"), fingerprint).hear(pc("hello") { put("v", 3) })
        assertTrue((newer.single() as Event.Refused).refusal.update)
    }
}
