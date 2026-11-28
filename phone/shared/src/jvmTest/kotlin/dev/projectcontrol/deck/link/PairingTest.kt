// The phone's pairing and sign-in, against tests/vectors/pairing.json (made by Python
// from the spec), and the QR code's link as the PC writes it.
package dev.projectcontrol.deck.link

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class PairingTest {
    private val vectors: JsonObject by lazy {
        val folder = System.getProperty("deck.vectors") ?: error("run me with Gradle: gradle -p phone :shared:jvmTest")
        Json.parseToJsonElement(File(folder, "pairing.json").readText()).jsonObject
    }

    private fun JsonObject.text(name: String) = getValue(name).jsonPrimitive.content

    @Test
    fun theCodeAndCommitMatchTheSpec() {
        val cases = vectors.getValue("pairing").jsonArray.map { it.jsonObject }
        check(cases.isNotEmpty())
        for (case in cases) {
            val phone = decode64(case.text("phoneNonce"))
            assertEquals(case.text("commit"), pairCommit(phone))
            val code = pairCode(decode64(case.text("fingerprint")), phone, decode64(case.text("pcNonce")))
            assertEquals(case.text("code"), code)
        }
    }

    @Test
    fun theSignInProofMatchesTheSpec() {
        val cases = vectors.getValue("signIn").jsonArray.map { it.jsonObject }
        check(cases.isNotEmpty())
        for (case in cases) {
            val proof = signInProof(case.text("secret"), case.text("challenge"), case.text("fingerprint"))
            assertEquals(case.text("proof"), proof)
        }
    }

    @Test
    fun theQrCodesLinkIsRead() {
        val fingerprint = "JTA7RlFcZ3J9iJOeqbS_ytXg6_YBDBciLThDTllkb3o"
        val ticket = "X2p1gIuWoay3ws3Y4-75BA"
        val link = "https://example.app/pair#v=2&h=192.168.1.20,10.0.0.5&p=8780&f=$fingerprint&t=$ticket&n=Streaming%20PC%20%C3%A9"
        val invite = readInvite(link)!!
        assertEquals(listOf("192.168.1.20", "10.0.0.5"), invite.hosts)
        assertEquals(8780, invite.port)
        assertEquals(fingerprint, invite.fingerprint)
        assertEquals(ticket, invite.ticket)
        assertEquals("Streaming PC é", invite.pcName)
    }

    @Test
    fun anythingElseIsNotAnInvite() {
        val good = "v=2&h=1.2.3.4&p=8780&f=JTA7RlFcZ3J9iJOeqbS_ytXg6_YBDBciLThDTllkb3o&t=X2p1gIuWoay3ws3Y4-75BA&n=PC"
        assertNull(readInvite("https://example.app/pair"))
        assertNull(readInvite("https://example.app/pair#" + good.replace("v=2", "v=3")), "a newer app's code")
        assertNull(readInvite("https://example.app/pair#" + good.replace("p=8780", "p=99999")))
        assertNull(readInvite("https://example.app/pair#" + good.replace("t=X2p1gIuWoay3ws3Y4-75BA", "t=short")))
        assertNull(readInvite("https://example.app/pair#" + good.replace("h=1.2.3.4", "h=")))
    }
}
