// The phone's signatures, as tests/vectors/signing.json says Python makes them.
package dev.projectcontrol.deck.link

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class SigningTest {
    private data class Case(val secret: String, val text: String, val sig: String)

    private val cases: List<Case> by lazy {
        val folder = System.getProperty("deck.vectors") ?: error("run me with Gradle: gradle -p phone :shared:jvmTest")
        val doc = Json.parseToJsonElement(File(folder, "signing.json").readText()).jsonObject
        doc.getValue("cases").jsonArray.map { row ->
            val case = row.jsonObject
            Case(
                case.getValue("secret").jsonPrimitive.content,
                case.getValue("text").jsonPrimitive.content,
                case.getValue("sig").jsonPrimitive.content,
            )
        }
    }

    @Test
    fun everyWorkedExampleSignsAsPythonDoes() {
        assertTrue(cases.size >= 10)
        for (case in cases) assertEquals(case.sig, sign(case.secret, case.text), case.text)
    }

    @Test
    fun aChangedTextGetsAnotherSignature() {
        for (case in cases) assertNotEquals(case.sig, sign(case.secret, case.text + " "))
    }

    @Test
    fun aSecretWithItsPaddingSignsTheSame() {
        val case = cases.first()
        assertEquals(case.sig, sign(case.secret + "=", case.text))
    }

    @Test
    fun aSecretThatIsntBase64urlIsRefused() {
        assertFailsWith<BadSecret> { sign("not a secret!", "hi") }
        assertFailsWith<BadSecret> { sign("", "hi") }
    }
}
