// Where this phone keeps its pairing: the app's private storage, never backed up
// (allowBackup is off), so the secret never leaves the phone. The secret itself is stored
// sealed by a key in the Android Keystore, which never leaves it (plan 5.24).
package dev.projectcontrol.deck

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import dev.projectcontrol.deck.link.Pairing
import dev.projectcontrol.deck.link.SecretBox
import dev.projectcontrol.deck.link.SecretKeep
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

/** The Keystore key that seals the pairing secret, made on first use; null if the
 *  Keystore won't give one (then the secret isn't stored, and the phone pairs again). */
private fun keystoreKey(): SecretKey? = runCatching {
    val alias = "pairing-secret"
    val store = java.security.KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    (store.getKey(alias, null) as? SecretKey) ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
        init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
    }.generateKey()
}.getOrNull()

data class Saved(val pairing: Pairing, val hosts: List<String>, val port: Int)

class PairingStore(context: Context) : dev.projectcontrol.deck.phone.PhoneKeep {
    private val prefs = context.getSharedPreferences("pairing", Context.MODE_PRIVATE)
    private val box = SecretBox(::keystoreKey)

    fun load(): Saved? {
        val id = prefs.getString("phone", null) ?: return null
        val secret = SecretKeep.read({ prefs.getString(it, null) }, box) ?: return null
        // A secret kept plain before 0.75.0: sealed now, and the plain copy removed
        if (prefs.contains(SecretKeep.PLAIN)) keepSecret(secret)
        val fingerprint = prefs.getString("fingerprint", null) ?: return null
        val hosts = prefs.getString("hosts", "").orEmpty().split(',').filter { it.isNotBlank() }
        val port = prefs.getInt("port", 0).takeIf { it > 0 } ?: return null
        return Saved(Pairing(id, secret, prefs.getString("pc", "").orEmpty(), fingerprint), hosts, port)
    }

    fun save(saved: Saved) {
        keepSecret(saved.pairing.secret)
        prefs.edit()
            .putString("phone", saved.pairing.phoneId)
            .putString("pc", saved.pairing.pcName)
            .putString("fingerprint", saved.pairing.fingerprint)
            .putString("hosts", saved.hosts.joinToString(","))
            .putInt("port", saved.port)
            .apply()
    }

    /** Store [secret] sealed, never plain; if it can't be sealed, store none. */
    private fun keepSecret(secret: String) {
        val edit = prefs.edit().remove(SecretKeep.PLAIN).remove(SecretKeep.SEALED)
        SecretKeep.entry(secret, box)?.let { (name, value) -> edit.putString(name, value) }
        edit.apply()
    }

    /** The app version this phone last opened, for What's new once (plan 6.94). */
    var seenVersion: String?
        get() = prefs.getString("seenVersion", null)
        set(value) = prefs.edit().putString("seenVersion", value).apply()

    /** Whether a PC is paired, without opening its secret: asked at every redraw. */
    val hasPc: Boolean get() = prefs.contains("phone")

    /** The keys the home screen widget showed last (id and name, a line each), for a phone
     *  that isn't connected now. */
    var widgetKeys: List<Pair<String, String>>?
        get() = prefs.getString("widgetKeys", null)?.lines()?.mapNotNull { line ->
            line.split('\t', limit = 2).takeIf { it.size == 2 }?.let { it[0] to it[1] }
        }
        set(value) = prefs.edit().putString("widgetKeys", value?.joinToString("\n") { (id, name) -> id + "\t" + name.replace(Regex("\\s+"), " ") }).apply()

    /** The PC's last deck message, so the app opens on the deck and not on a waiting page. */
    var lastDeck: String?
        get() = prefs.getString("lastDeck", null)
        set(value) = prefs.edit().putString("lastDeck", value).apply()

    /** Look: the scene this phone is the tally light for, or none. */
    override var tallyScene: String?
        get() = prefs.getString("tally", null)
        set(value) = prefs.edit().putString("tally", value).apply()

    /** The whole-screen job the PC gave: "clock", "helper", or none. */
    override var jobScreen: String?
        get() = prefs.getString("jobScreen", null)
        set(value) = prefs.edit().putString("jobScreen", value).apply()

    /** The desk sign this phone shows, or none. */
    override var deskSign: String?
        get() = prefs.getString("deskSign", null)
        set(value) = prefs.edit().putString("deskSign", value).apply()

    fun forget() {
        val tally = tallyScene
        val size = keySize
        val words = language
        val count = countdown
        val text = textSize
        val panicSide = panicLeft
        val moves = effects
        val mine = options
        val toured = tourDone
        val greeted = welcomed
        val show = plan
        val every = reminder
        prefs.edit().clear().apply()
        plan = show
        reminder = every
        textSize = text
        panicLeft = panicSide
        effects = moves
        options = mine // how this phone behaves isn't part of the pairing; its name on the PC is
        tourDone = toured
        welcomed = greeted
        countdown = count
        keySize = size // how the keys look isn't part of the pairing
        tallyScene = tally
        language = words
    }

    /** Look › Language: "English" or "Hindi". */
    override var language: String
        get() = prefs.getString("language", "").orEmpty()
        set(value) = prefs.edit().putString("language", value).apply()

    /** The countdown before going live, in seconds; 0 is Off. */
    override var countdown: Int
        get() = prefs.getInt("countdown", 3)
        set(value) = prefs.edit().putInt("countdown", value).apply()

    /** Look: the key size the person chose on this phone. */
    override var keySize: String
        get() = prefs.getString("keySize", "Medium").orEmpty()
        set(value) = prefs.edit().putString("keySize", value).apply()

    /** Look: text size in percent, 100 to 200. */
    override var textSize: Int
        get() = prefs.getInt("textSize", 100)
        set(value) = prefs.edit().putInt("textSize", value).apply()

    /** Look › Panic on the left, for people who hold the phone in their left hand. */
    override var panicLeft: Boolean
        get() = prefs.getBoolean("panicLeft", false)
        set(value) = prefs.edit().putBoolean("panicLeft", value).apply()

    /** Look › Pages on this phone: every deck's page order and hidden pages, as JSON. */
    override var pageLayouts: String?
        get() = prefs.getString("pageLayouts", null)
        set(value) = prefs.edit().putString("pageLayouts", value).apply()

    /** The first-time cards were finished or skipped on this phone. */
    override var signFollows: Boolean
        get() = prefs.getBoolean("signFollows", false)
        set(value) = prefs.edit().putBoolean("signFollows", value).apply()

    /** The welcome screen was passed (plan 6.73); kept when pairing is reset. */
    override var welcomed: Boolean
        get() = prefs.getBoolean("welcomed", false)
        set(value) = prefs.edit().putBoolean("welcomed", value).apply()

    override var tourDone: Boolean
        get() = prefs.getBoolean("tourDone", false)
        set(value) = prefs.edit().putBoolean("tourDone", value).apply()

    /** Whether this phone's own plan went to the PC (the PC keeps it from 0.62.0). */
    override var planSent: Boolean
        get() = prefs.getBoolean("planSent", false)
        set(value) = prefs.edit().putBoolean("planSent", value).apply()

    /** The show plan made on this phone, as JSON. */
    override var plan: String?
        get() = prefs.getString("plan", null)
        set(value) = prefs.edit().putString("plan", value).apply()

    /** The reminder's minutes; 0 is Off. */
    override var reminder: Int
        get() = prefs.getInt("reminder", 0)
        set(value) = prefs.edit().putInt("reminder", value).apply()

    /** Reminders by the clock, made on this phone. */
    override var clockReminders: String?
        get() = prefs.getString("clockReminders", null)
        set(value) = prefs.edit().putString("clockReminders", value).apply()

    /** Look › Effects: Auto, Full or Light. */
    override var effects: String
        get() = prefs.getString("effects", "Auto").orEmpty()
        set(value) = prefs.edit().putString("effects", value).apply()

    /** Look › This phone: buzz, upright, bars, screen on, dim (see `encodeOptions`). */
    override var options: String?
        get() = prefs.getString("options", null)
        set(value) = prefs.edit().putString("options", value).apply()

    /** The name this phone last gave itself on the PC, or none. */
    override var phoneLabel: String?
        get() = prefs.getString("phoneLabel", null)
        set(value) = prefs.edit().putString("phoneLabel", value).apply()
}
