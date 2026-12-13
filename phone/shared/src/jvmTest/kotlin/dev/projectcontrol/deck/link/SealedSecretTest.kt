package dev.projectcontrol.deck.link

import javax.crypto.KeyGenerator
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull

/** Plan 5.24, with a stand-in key store: a key made here plays the Android Keystore's. */
class SealedSecretTest {
    private fun key() = KeyGenerator.getInstance("AES").apply { init(256) }.generateKey()
    private val secret = "c2VjcmV0LXRoYXQtc2lnbnMtZXZlcnktbWVzc2FnZQ"

    @Test
    fun aNewPairingStoresOnlyTheSealedSecret() {
        val box = SecretBox(key().let { { it } })
        val store = mutableMapOf<String, String>()
        val (name, value) = assertNotNull(SecretKeep.entry(secret, box))
        store[name] = value
        assertEquals(setOf(SecretKeep.SEALED), store.keys, "no plain secret is stored")
        assertFalse(secret in value, "the stored value doesn't hold the secret")
        assertEquals(secret, SecretKeep.read(store::get, box))
    }

    @Test
    fun eachSealIsDifferentAndOnlyItsKeyOpensIt() {
        val box = SecretBox(key().let { { it } })
        val once = box.seal(secret)!!
        val twice = box.seal(secret)!!
        assertFalse(once == twice, "a fresh nonce each time")
        assertNull(SecretBox(key().let { { it } }).open(once), "another key can't open it")
        val changed = once.dropLast(4) + if (once.endsWith("AAAA")) "BBBB" else "AAAA"
        assertNull(box.open(changed), "a changed box fails to open")
    }

    @Test
    fun noKeyMeansNothingStored() {
        val box = SecretBox { null }
        assertNull(SecretKeep.entry(secret, box))
    }

    @Test
    fun anOldPlainSecretIsStillRead() {
        val box = SecretBox(key().let { { it } })
        val old = mapOf(SecretKeep.PLAIN to secret)
        assertEquals(secret, SecretKeep.read(old::get, box))
    }
}
