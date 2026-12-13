// What the phone app is doing: pairing, reaching its PC, or showing the deck. It owns
// the one connection, keeps the pairing, and comes back by itself when the PC does.
package dev.projectcontrol.deck

import androidx.compose.ui.graphics.asImageBitmap
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.Connection
import dev.projectcontrol.deck.link.Event
import dev.projectcontrol.deck.link.LinkUpdate
import dev.projectcontrol.deck.link.Start
import dev.projectcontrol.deck.link.readInvite
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.readDeck
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put

sealed interface Screen {
    data object Unpaired : Screen
    /** Skip for now: an example deck before pairing. */
    data object Sample : Screen
    data class Reaching(val pcName: String) : Screen
    data class Problem(val words: String, val canRetry: Boolean) : Screen
    data object Live : Screen
    data object Looking : Screen
    data class Choosing(val pcs: List<FoundPc>) : Screen
    data class Code(val digits: String, val pcName: String) : Screen
}

class PhoneController(
    private val store: PairingStore,
    private val finder: PcFinder? = null,
    /** A short buzz when Mic Guard warns: the PC never makes a sound (CLAUDE.md). */
    private val buzz: () -> Unit = {},
    /** This phone's own news for its PC: battery, network, versions, a slow phone. */
    private val about: () -> JsonObject = { JsonObject(emptyMap()) },
    /** Look › Buzz when I tap, on the PC's answer to a key (plan 6.86): true when it worked. */
    private val answered: (Boolean) -> Unit = {},
) {
    private var healthSentAt = 0L

    /** Tell the PC how this phone is (Phones and Home there). Quiet: never a toast. */
    private fun sendHealth() {
        val link = connection ?: return
        val mine = about()
        val weak = (mine["weak"] as? JsonPrimitive)?.contentOrNull == "true"
        val reduced = (mine["reduced"] as? JsonPrimitive)?.contentOrNull == "true"
        val light = effects == dev.projectcontrol.deck.ui.Effects.Auto && !dev.projectcontrol.deck.ui.effectsOn(effects, weak, reduced)
        val message = JsonObject(
            mine - "weak" - "reduced" + mapOf(
                "type" to JsonPrimitive("health"),
                "effects" to JsonPrimitive(effects.words),
                "light" to JsonPrimitive(light),
                "id" to JsonPrimitive((nextId++).toString()),
            ),
        )
        val timed = tapTimes.onto(message)
        if (link.send(timed)) {
            tapTimes.sent(timed)
            healthSentAt = android.os.SystemClock.elapsedRealtime()
        }
    }

    var screen: Screen by mutableStateOf(Screen.Unpaired)
        private set

    /** This phone's own log (plan 6.74): connects, drops and problems only. */
    val log = dev.projectcontrol.deck.ui.PhoneLog()

    private fun logStep(what: String) {
        val time = java.text.SimpleDateFormat("yyyy-MM-dd HH:mm:ss", java.util.Locale.ROOT).format(java.util.Date())
        log.add(time, what)
    }
    var deck: Deck? by mutableStateOf(null)
        private set
    var state: JsonObject? by mutableStateOf(null)
        private set
    var toast: String? by mutableStateOf(null)
    /** The last note that may wait while live (Look › Hold pop-ups while live): a PC's
     *  answer that says it worked, never Panic's or Undo's, never a failure. */
    var holdableToast: String? by mutableStateOf(null)
        private set
    /** Messages whose answers always show: Panic and Undo. */
    private val safetyIds = mutableSetOf<String>()
    /** Key taps waiting for their answer: a tap that worked answers on the key, never in a note. */
    private val tapIds = mutableSetOf<String>()

    /** A note (plan 5.5): it shows in the deck's top line for 4 s, then goes by itself. */
    private fun note(words: String?) {
        toast = words
        main.removeCallbacks(clearNote)
        if (words != null) main.postDelayed(clearNote, dev.projectcontrol.deck.ui.NOTE_FOR)
    }
    private val clearNote = Runnable { toast = null }
    var alerts: Map<String, String> by mutableStateOf(emptyMap())
        private set
    var sounds: List<dev.projectcontrol.deck.ui.BoardSound> by mutableStateOf(emptyList())
        private set

    fun playSound(id: String) = send(buildJsonObject { put("type", "sound"); put("sound", id) })

    fun stopSound() = send(buildJsonObject { put("type", "sound_stop") })

    fun soundTest(on: Boolean) = send(buildJsonObject { put("type", "sound_test"); put("on", on) })
    var keySize: dev.projectcontrol.deck.ui.KeySize by mutableStateOf(
        dev.projectcontrol.deck.ui.KeySize.entries.firstOrNull { it.name == store.keySize } ?: dev.projectcontrol.deck.ui.KeySize.Medium,
    )
        private set

    var chat: List<dev.projectcontrol.deck.chat.ChatLine> by mutableStateOf(emptyList())
        private set
    private var readers: List<() -> Unit> = emptyList()

    /** Each chat source that has stopped working, with its plain-words note (plan 5.25). */
    var chatTrouble: Map<String, String> by mutableStateOf(emptyMap())
        private set

    /** Chat pinned and hidden on this phone only; both clear when the stream ends. */
    var chatPinned: dev.projectcontrol.deck.chat.ChatLine? by mutableStateOf(null)
        private set
    var chatHidden: List<dev.projectcontrol.deck.chat.ChatLine> by mutableStateOf(emptyList())
        private set
    private var wasLive = false

    fun pinChat(line: dev.projectcontrol.deck.chat.ChatLine?) {
        chatPinned = line
    }

    fun hideChat(line: dev.projectcontrol.deck.chat.ChatLine) {
        chatHidden = chatHidden + line
        if (chatPinned == line) chatPinned = null
    }

    fun undoHideChat() {
        chatHidden = chatHidden.dropLast(1)
    }
    private var following: Triple<String?, String?, String?>? = null

    /** Follow the deck's Twitch, YouTube and Kick chats: read them on this phone, the last
     *  100 lines together. Chat goes from those sites to this phone only. */
    private fun followChat(twitch: String?, youtube: String?, kick: String?) {
        val wanted = Triple(twitch, youtube, kick)
        if (wanted == following) return
        readers.forEach { it() }
        following = wanted
        chat = emptyList()
        chatTrouble = emptyMap()
        val add: (dev.projectcontrol.deck.chat.ChatLine) -> Unit = { line -> main.post { chat = (chat + line).takeLast(100) } }
        fun trouble(source: String): (String?) -> Unit = { note ->
            main.post { chatTrouble = if (note == null) chatTrouble - source else chatTrouble + (source to note) }
        }
        val started = mutableListOf<() -> Unit>()
        twitch?.let { channel ->
            val reader = dev.projectcontrol.deck.chat.TwitchChat(channel, add, trouble("twitch")).also { it.start() }
            started += reader::stop
        }
        youtube?.let { dev.projectcontrol.deck.chat.youtubeTarget(it) }?.let { target ->
            val reader = dev.projectcontrol.deck.chat.YouTubeChat(target, add, onTrouble = trouble("youtube")).also { it.start() }
            started += reader::stop
        }
        kick?.let { channel ->
            val reader = dev.projectcontrol.deck.chat.KickChat(channel, add, onTrouble = trouble("kick")).also { it.start() }
            started += reader::stop
        }
        readers = started
    }

    var tallyScene: String? by mutableStateOf(store.tallyScene)
        private set

    /** The desk sign this phone shows (kept on this phone), or none. */
    var deskSign: String? by mutableStateOf(store.deskSign)
        private set

    fun chooseDeskSign(sign: String?) {
        deskSign = sign
        store.deskSign = sign
    }

    fun chooseTally(scene: String?) {
        tallyScene = scene
        store.tallyScene = scene
    }

    /** The PC's job wants chat open (true) or closed (false); null once the deck took it. */
    var jobChat: Boolean? by mutableStateOf(null)
        private set

    fun jobChatTaken() {
        jobChat = null
    }

    /** Clock or Helper: the whole screen, until Deck is tapped. */
    var jobScreen: String? by mutableStateOf(store.jobScreen?.takeIf { it in dev.projectcontrol.deck.ui.JOB_SCREENS })
        private set

    fun chooseJobScreen(job: String?) {
        jobScreen = job?.takeIf { it in dev.projectcontrol.deck.ui.JOB_SCREENS }
        store.jobScreen = jobScreen
    }

    /** Identify: the name to show big for a moment, or none. */
    var identifying: String? by mutableStateOf(null)
        private set

    fun identified() {
        identifying = null
    }

    /** The PC picked this phone's job: it shows that, as if picked here. */
    private fun takeJob(job: dev.projectcontrol.deck.model.PhoneJob) {
        chooseJobScreen(
            when (job) {
                dev.projectcontrol.deck.model.PhoneJob.Clock -> "clock"
                dev.projectcontrol.deck.model.PhoneJob.Helper -> "helper"
                else -> null
            },
        )
        chooseTally((job as? dev.projectcontrol.deck.model.PhoneJob.Tally)?.scene)
        chooseDeskSign((job as? dev.projectcontrol.deck.model.PhoneJob.Sign)?.words)
        jobChat = job == dev.projectcontrol.deck.model.PhoneJob.Chat
    }

    /** Look › Language: the words this phone shows. */
    var language: dev.projectcontrol.deck.ui.Language by mutableStateOf(
        dev.projectcontrol.deck.ui.Language.entries.firstOrNull { it.name == store.language } ?: dev.projectcontrol.deck.ui.Language.English,
    )
        private set

    fun chooseLanguage(choice: dev.projectcontrol.deck.ui.Language) {
        language = choice
        store.language = choice.name
    }

    fun chooseKeySize(size: dev.projectcontrol.deck.ui.KeySize) {
        keySize = size
        store.keySize = size.name
    }

    /** Look › Effects: Auto, Full or Light. */
    var effects: dev.projectcontrol.deck.ui.Effects by mutableStateOf(
        dev.projectcontrol.deck.ui.Effects.entries.firstOrNull { it.name == store.effects } ?: dev.projectcontrol.deck.ui.Effects.Auto,
    )
        private set

    fun chooseEffects(choice: dev.projectcontrol.deck.ui.Effects) {
        effects = choice
        store.effects = choice.name
        sendHealth()
    }

    /** Look: text size in percent, 100 to 200. */
    var textSize: Int by mutableStateOf(store.textSize.coerceIn(100, 200))
        private set

    fun chooseTextSize(size: Int) {
        textSize = size.coerceIn(100, 200)
        store.textSize = textSize
    }

    /** Look: Panic at the left end of the bar instead of the right. */
    var panicLeft: Boolean by mutableStateOf(store.panicLeft)
        private set

    fun choosePanicLeft(left: Boolean) {
        panicLeft = left
        store.panicLeft = left
    }

    /** Look › This phone: buzz, upright, bars, screen on, dim. */
    var options: dev.projectcontrol.deck.ui.PhoneOptions by mutableStateOf(dev.projectcontrol.deck.ui.decodeOptions(store.options))
        private set

    fun chooseOptions(choice: dev.projectcontrol.deck.ui.PhoneOptions) {
        options = choice
        store.options = dev.projectcontrol.deck.ui.encodeOptions(choice)
    }

    /** This phone's name on the PC: the one it last gave itself, or the one it paired with. */
    var phoneLabel: String by mutableStateOf(store.phoneLabel ?: phoneName())
        private set

    /** Rename this phone on the PC; the name changes here only once the PC says so. */
    fun rename(name: String) {
        val wanted = dev.projectcontrol.deck.ui.phoneNameToSend(name) ?: return
        send(buildJsonObject { put("type", "rename_me"); put("name", wanted) }) { answer ->
            val ok = (answer["ok"] as? JsonPrimitive)?.booleanOrNull == true
            if (ok) {
                // The name as the PC kept it (trimmed, shortened)
                val kept = (answer["name"] as? JsonPrimitive)?.contentOrNull?.ifBlank { null } ?: wanted
                phoneLabel = kept
                store.phoneLabel = kept
            }
        }
    }

    /** Unpairing from this phone: the PC lets it go, then this phone forgets the PC. */
    private var leaving = false

    fun unpair() {
        leaving = true
        if (!send(buildJsonObject { put("type", "forget_me") })) {
            // The PC can't hear it now: this phone forgets anyway; the PC still lists it until
            // it's removed there (Phones)
            return left()
        }
        main.postDelayed({ if (leaving) left() }, 2000)
    }

    private fun left() {
        leaving = false
        pairAgain()
        phoneLabel = phoneName()
    }

    /** Look › Pages on this phone: each deck's order and hidden pages, by deck id. */
    var pageLayouts: Map<String, dev.projectcontrol.deck.ui.PageLayout> by mutableStateOf(dev.projectcontrol.deck.ui.decodeLayouts(store.pageLayouts))
        private set

    fun choosePageLayout(deckId: String, layout: dev.projectcontrol.deck.ui.PageLayout) {
        pageLayouts = pageLayouts + (deckId to layout)
        store.pageLayouts = dev.projectcontrol.deck.ui.encodeLayouts(pageLayouts)
    }
    /** The check before going live, open when a key that starts the stream found problems. */
    var checkOpen by mutableStateOf(false)
        private set
    /** What still stands between the person and going live. */
    var check: List<CheckLine> by mutableStateOf(emptyList())
        private set
    /** What passed, folded away under the problems. */
    var passed: List<String> by mutableStateOf(emptyList())
        private set
    var goLive: dev.projectcontrol.deck.ui.GoLive by mutableStateOf(dev.projectcontrol.deck.ui.GoLive.Checking)
        private set
    /** The countdown before going live, in seconds (0 is Off), kept on this phone. */
    var countdown: Int by mutableStateOf(store.countdown)
        private set
    private var checkVertical = false
    private val tick = Runnable { countDown() }

    private val main = Handler(Looper.getMainLooper())
    // Snapshot state, so the home screen widget hears when the link goes
    private var connection: Connection? by mutableStateOf(null)
    private var nextId = 1

    /** The window is on screen. Work only the window shows (Preview's pictures, number
     *  keys, chat) runs only then, even while the link stays open for the notification. */
    var windowShown = false
        private set

    fun windowOpened() {
        windowShown = true
        if (previewOpen) {
            askedAt = 0
            main.removeCallbacks(pictureTick)
            main.post(pictureTick)
        }
        keepNumbersComing()
        deck?.let { followChat(it.twitch, it.youtube, it.kick) }
    }

    fun windowClosed() {
        windowShown = false
        main.removeCallbacks(pictureTick)
        main.removeCallbacks(numbersTick)
        numbersRunning = false
        followChat(null, null, null)
    }

    /** Reach the PC unless the link is already up or on its way (it outlives the window
     *  while live, for the notification and the tiles). */
    fun startIfNeeded() {
        if (connection == null) start()
    }

    /** Connected to the PC now: signed in, the link up. */
    val connected: Boolean get() = connection != null && screen == Screen.Live

    /** A tile or the notification: `clip` or `mute_everywhere`, nothing else (the PC
     *  refuses any other). The PC's answer goes to `answered`. */
    fun quick(what: String, answered: (String) -> Unit = {}) {
        val sent = send(buildJsonObject { put("type", "quick"); put("what", what) }) { answer ->
            answered((answer["toast"] as? JsonPrimitive)?.contentOrNull.orEmpty())
        }
        if (!sent) answered("Not connected")
    }

    /** The Panic tile: the app opens on the question, never straight to Panic. */
    fun askPanic() {
        if (connected) askingPanic = true
    }

    fun start() {
        val saved = store.load() ?: return run { screen = Screen.Unpaired }
        connect(saved.hosts, saved.port, saved.pairing.fingerprint, Start.SignIn(saved.pairing), saved.pairing.pcName)
    }

    /** The QR code's text, from the scanner. */
    fun scanned(text: String) {
        val invite = readInvite(text)
            ?: return run { screen = Screen.Problem("That QR code isn't from your PC app. Open Phones, Add a phone on the PC and scan that.", false) }
        pendingHosts = invite.hosts to invite.port
        connect(invite.hosts, invite.port, invite.fingerprint, Start.WithTicket(invite.ticket, phoneName()), invite.pcName)
    }

    /** Pairing without the camera: list the PCs on the Wi-Fi. */
    fun lookForPcs() {
        val search = finder ?: return
        stop()
        screen = Screen.Looking
        search.list { pcs -> screen = Screen.Choosing(pcs) }
    }

    /** The person picked their PC: both screens will show the same six digits. */
    fun pairWith(pc: FoundPc) {
        val nonce = ByteArray(16).also { java.security.SecureRandom().nextBytes(it) }
        pendingHosts = listOf(pc.host) to pc.port
        pairingWith = pc.name
        connect(listOf(pc.host), pc.port, pc.fingerprint, Start.WithNumbers(phoneName(), nonce), pc.name)
    }

    private var pairingWith = ""

    /** A tap, or with `slot` a long press ("long_press") or two taps ("double_tap"). */
    fun press(key: Key, slot: String? = null) {
        val current = deck ?: return
        checkVertical = key.kind.startsWith("vertical.")
        val tapped = dev.projectcontrol.deck.ui.KeyPress(
            key, android.os.SystemClock.elapsedRealtime(), dev.projectcontrol.deck.model.keyState(key, state).first,
        )
        val talk = when (slot) {
            dev.projectcontrol.deck.model.PTT_DOWN -> "down"
            dev.projectcontrol.deck.model.PTT_UP -> "up"
            else -> null
        }
        val sent = send(buildJsonObject {
            put("type", "press"); put("deck", current.id); put("key", key.id)
            if (talk != null) put("ptt", talk) else if (slot != null) put("slot", slot)
        }) { ack ->
            val ok = (ack["ok"] as? JsonPrimitive)?.booleanOrNull != false
            // Touch to the PC's answer, which waits for OBS: for the test report
            if (ok) tapTimes.answered(android.os.SystemClock.elapsedRealtime() - tapped.at)
            if (presses[key.id] !== tapped) return@send // a newer tap took over
            presses[key.id] = tapped.copy(
                answer = if (ok) dev.projectcontrol.deck.ui.Answer.Done else dev.projectcontrol.deck.ui.Answer.Failed,
                answeredAt = android.os.SystemClock.elapsedRealtime(),
            )
            refreshPresses()
        }
        if (!sent) return
        presses[key.id] = tapped
        main.removeCallbacks(pressTick)
        main.post(pressTick)
    }

    /** What keys say while their taps wait for OBS, by key id (Switching…, Didn't work). */
    var keyWords: Map<String, String> by mutableStateOf(emptyMap())
        private set
    private val presses = mutableMapOf<String, dev.projectcontrol.deck.ui.KeyPress>()
    private val pressTick = object : Runnable {
        override fun run() {
            refreshPresses()
            if (presses.isNotEmpty()) main.postDelayed(this, 50)
        }
    }

    private fun refreshPresses() {
        val now = android.os.SystemClock.elapsedRealtime()
        val words = mutableMapOf<String, String>()
        for ((id, tap) in presses.toList()) {
            val current = dev.projectcontrol.deck.model.keyState(tap.key, state).first
            if (dev.projectcontrol.deck.ui.pressOver(tap, now, current)) {
                presses.remove(id)
            } else {
                dev.projectcontrol.deck.ui.pressWords(tap, now, current)?.let { words[id] = it }
            }
        }
        if (words != keyWords) keyWords = words
    }

    fun useDeck(name: String) = send(buildJsonObject { put("type", "profile"); put("name", name) })

    // "key:<id>" is a slider key (plan 6.50): the PC sets only that key's own sound
    fun volume(which: String, volume: Int) =
        send(buildJsonObject { put("type", "level"); levelTarget(which); put("volume", volume) })

    fun mute(which: String, mute: Boolean) =
        send(buildJsonObject { put("type", "level"); levelTarget(which); put("mute", mute) })

    private fun kotlinx.serialization.json.JsonObjectBuilder.levelTarget(which: String) {
        if (which.startsWith("key:")) put("key", which.removePrefix("key:")) else put("which", which)
    }

    /** The bar's Mic: OBS mutes or unmutes it; the bar shows what OBS confirms. */
    fun mic() = send(buildJsonObject { put("type", "mic") })

    fun fix(what: String) = send(buildJsonObject { put("type", "fix"); put("what", what) })

    fun fixSafe() = fix("safe")

    /** Skip for now: look at an example deck; Pair with your PC comes back here. */
    /** The welcome screen shows once, before the first pairing (plan 6.73). */
    var welcomed: Boolean by mutableStateOf(store.welcomed)
        private set

    fun welcome(sample: Boolean = false) {
        welcomed = true
        store.welcomed = true
        if (sample) skipPairing()
    }

    fun skipPairing() {
        if (screen == Screen.Unpaired) screen = Screen.Sample
    }

    fun backToPairing() {
        if (screen == Screen.Sample) screen = Screen.Unpaired
    }

    fun chooseCountdown(seconds: Int) {
        countdown = seconds
        store.countdown = seconds
    }

    /**
     * The person saw the check and goes live: after the countdown, if there is one. Only at
     * zero is OBS asked, so Cancel never has anything to take back.
     */
    fun goLiveAnyway() {
        if (countdown <= 0) return startStream()
        goLive = dev.projectcontrol.deck.ui.GoLive.Counting(countdown)
        main.postDelayed(tick, 1000)
    }

    private fun countDown() {
        val counting = goLive as? dev.projectcontrol.deck.ui.GoLive.Counting ?: return
        if (counting.left <= 1) return startStream()
        goLive = dev.projectcontrol.deck.ui.GoLive.Counting(counting.left - 1)
        main.postDelayed(tick, 1000)
    }

    fun cancelCountdown() {
        main.removeCallbacks(tick)
        goLive = dev.projectcontrol.deck.ui.GoLive.Checking
    }

    private fun startStream() {
        goLive = dev.projectcontrol.deck.ui.GoLive.Starting
        if (!sendGoLive()) goLive = dev.projectcontrol.deck.ui.GoLive.Checking
    }

    private fun sendGoLive(): Boolean =
        send(buildJsonObject { put("type", "go_live"); put("vertical", checkVertical) }) { ack ->
            // OBS said no: back to the check, with the reason as a toast
            val failed = (ack["ok"] as? JsonPrimitive)?.contentOrNull == "false"
            if (failed && goLive == dev.projectcontrol.deck.ui.GoLive.Starting) goLive = dev.projectcontrol.deck.ui.GoLive.Checking
        }

    fun closeCheck() {
        main.removeCallbacks(tick)
        checkOpen = false
        check = emptyList()
        passed = emptyList()
        goLive = dev.projectcontrol.deck.ui.GoLive.Checking
    }

    fun meantIt() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "meant_it") })
    fun guardUnmute() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "unmute") })
    /** Mic Guard's call program and the voice level, beside its alert. */
    var guardApp: String? by mutableStateOf(null)
        private set
    var voiceDb: Float? by mutableStateOf(null)
        private set

    fun quietOnPurpose() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "quiet") })
    fun guardPause() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "pause") })

    fun micSettings() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "mic_settings") })
    fun guardResume() = send(buildJsonObject { put("type", "mic_guard"); put("answer", "resume") })

    /** Panic's sheet: open from the tap; `panicItems` is null until the PC answers. */
    var panicOpen by mutableStateOf(false)
        private set
    var panicItems: List<dev.projectcontrol.deck.ui.PanicItem>? by mutableStateOf(null)
        private set
    /** The PC's Settings say to ask "Hide the stream now?" first. */
    var panicAskFirst by mutableStateOf(false)
        private set
    var askingPanic by mutableStateOf(false)
        private set

    /** The Panic button: asks first only if the person turned that on. */
    fun panicTapped() {
        if (panicAskFirst) askingPanic = true else panic()
    }

    fun cancelPanic() {
        askingPanic = false
    }

    /** Panic: all of it, or (when Panic asks first) one part the PC names: mic, camera, scene, sound. */
    fun panic(only: String? = null) {
        askingPanic = false
        panicOpen = true
        panicItems = null
        val sent = send(buildJsonObject { put("type", "panic"); if (only != null) put("only", only) }) { ack ->
            val items = dev.projectcontrol.deck.ui.readPanicItems(ack)
            if (items == null || items.isEmpty()) panicOpen = false else panicItems = items // an older PC: the toast says it
        }
        if (!sent) closePanic() // nothing was hidden: the toast says the PC isn't there
    }

    fun bringBack(item: Int) {
        send(buildJsonObject { put("type", "bring_back"); put("item", item) }) { ack ->
            if ((ack["ok"] as? JsonPrimitive)?.contentOrNull == "true") {
                panicItems = panicItems?.map { if (it.item == item) it.copy(back = true) else it }
            }
        }
    }

    fun panicAgain() {
        val failed = dev.projectcontrol.deck.ui.failedItems(panicItems.orEmpty())
        if (failed.isEmpty()) return
        send(buildJsonObject {
            put("type", "panic_again")
            put("items", kotlinx.serialization.json.JsonArray(failed.map { JsonPrimitive(it) }))
        }) { ack ->
            val again = dev.projectcontrol.deck.ui.readPanicItems(ack) ?: return@send
            panicItems = panicItems?.let { dev.projectcontrol.deck.ui.mergePanicItems(it, again) }
        }
    }

    fun undoAll() {
        send(buildJsonObject { put("type", "undo") }) { ack ->
            if ((ack["ok"] as? JsonPrimitive)?.contentOrNull == "true") closePanic()
        }
    }

    /** Panic's sheet: the stream ends only after the bar filled (held), as OBS confirms. */
    fun endStream() = send(buildJsonObject { put("type", "quick"); put("what", "end_stream") })

    /** Mark the moment from chat: a mark in After the stream (and a chapter, when OBS records one). */
    fun markFromChat() = send(buildJsonObject { put("type", "mark") })

    fun closePanic() {
        panicOpen = false
        panicItems = null
    }

    fun undo() = send(buildJsonObject { put("type", "undo") })

    fun pairAgain() {
        stop()
        store.forget()
        alerts = emptyMap()
        voiceDb = null
        deck = null
        state = null
        screen = Screen.Unpaired
    }

    /** The Preview page: open, and the last pictures OBS sent (scene name and image). */
    var previewOpen by mutableStateOf(false)
        private set
    var programPicture: Pair<String, androidx.compose.ui.graphics.ImageBitmap>? by mutableStateOf(null)
        private set
    var previewPicture: Pair<String, androidx.compose.ui.graphics.ImageBitmap>? by mutableStateOf(null)
        private set
    private var askedAt = 0L

    /** A picture about every 2 s, only while the page is open, never two asks at once. */
    private val pictureTick = object : Runnable {
        override fun run() {
            if (!previewOpen || !windowShown) return
            if (!options.scenePictures) { // Look › This phone: no pictures asked for
                main.postDelayed(this, 2000)
                return
            }
            val now = android.os.SystemClock.elapsedRealtime()
            if (now - askedAt > 5000) {
                askedAt = now
                val studio = dev.projectcontrol.deck.ui.previewScene(state) != null
                askPicture("program") { if (studio) askPicture("preview") { askedAt = 0 } else askedAt = 0 }
            }
            main.postDelayed(this, 2000)
        }
    }

    private val quietIds = mutableSetOf<String>()

    private fun askPicture(which: String, then: () -> Unit) {
        quietIds += nextId.toString() // the id send() gives it
        val sent = send(buildJsonObject { put("type", "picture"); put("which", which) }) { ack ->
            val scene = (ack["scene"] as? JsonPrimitive)?.contentOrNull
            val image = (ack["image"] as? JsonPrimitive)?.contentOrNull?.let(::decodePicture)
            val picture = if (scene != null && image != null) scene to image else null
            if (which == "program") programPicture = picture else previewPicture = picture
            then()
        }
        if (!sent) askedAt = 0
    }

    fun openPreview(open: Boolean) {
        previewOpen = open
        main.removeCallbacks(pictureTick)
        if (open) {
            askedAt = 0
            main.post(pictureTick)
        } else {
            programPicture = null
            previewPicture = null
        }
    }

    /** Live numbers for number keys, from OBS's stream status; asked about every 2 s
     *  only while a key showing one is on screen. Null until the PC answers. */
    var numbers: JsonObject? by mutableStateOf(null)
        private set
    private var wantNumbers = false
    private var numbersAskedAt = 0L
    private var numbersRunning = false

    private val numbersTick = object : Runnable {
        override fun run() {
            if (!wantNumbers || connection == null || !windowShown) {
                numbersRunning = false
                return
            }
            val now = android.os.SystemClock.elapsedRealtime()
            if (now - numbersAskedAt > 5000) {
                numbersAskedAt = now
                quietIds += nextId.toString() // answers never toast
                val sent = send(buildJsonObject { put("type", "numbers") }) { ack ->
                    numbers = ack["numbers"] as? JsonObject
                    numbersAskedAt = 0
                }
                if (!sent) numbersAskedAt = 0
            }
            main.postDelayed(this, 2000)
        }
    }

    fun wantNumbers(want: Boolean) {
        if (want == wantNumbers) return
        wantNumbers = want
        if (!want) numbers = null // a number is never shown stale
        keepNumbersComing()
    }

    private fun keepNumbersComing() {
        if (!wantNumbers || numbersRunning || connection == null || !windowShown) return
        numbersRunning = true
        numbersAskedAt = 0
        main.post(numbersTick)
    }

    /** The show plan (module 52), kept on this phone, and the run in progress. */
    var plan: List<dev.projectcontrol.deck.ui.Part> by mutableStateOf(dev.projectcontrol.deck.ui.decodePlan(store.plan))
        private set
    var planRun: dev.projectcontrol.deck.ui.PlanRun? by mutableStateOf(null)
        private set
    var reminder: Int by mutableStateOf(store.reminder)
        private set
    /** This phone's clock, a tick a second while the plan or a reminder runs. */
    var clock: Long by mutableStateOf(android.os.SystemClock.elapsedRealtime())
        private set
    private var remindingSince = 0L
    private var planTicking = false

    private val planTick = object : Runnable {
        override fun run() {
            val before = clock
            val now = android.os.SystemClock.elapsedRealtime()
            clock = now
            val run = planRun
            if (run != null) {
                val cue = dev.projectcontrol.deck.ui.cueBetween(
                    dev.projectcontrol.deck.ui.partLeft(plan, run, before),
                    dev.projectcontrol.deck.ui.partLeft(plan, run, now),
                )
                when (cue) {
                    dev.projectcontrol.deck.ui.Cue.OneMinute -> { buzz(); note("1 minute left") }
                    dev.projectcontrol.deck.ui.Cue.TimeUp -> { buzz(); note("Time's up") }
                    null -> {}
                }
            }
            val block = focus
            if (block != null && dev.projectcontrol.deck.ui.focusLeft(block, now) <= 0) {
                focus = null
                // Done? once per focus block, quietly: no sound, no buzz. A break just ends.
                focusAsk = !block.isBreak
                if (!block.isBreak) sendDeskSign("Free")
            }
            if (dev.projectcontrol.deck.ui.reminderBetween(remindingSince, reminder, before, now)) {
                buzz()
                note("Reminder")
            }
            planTicking = needsTicks()
            if (planTicking) main.postDelayed(this, 1000)
        }
    }

    /** Tick once a second while the plan or a reminder runs; one tick at a time. */
    private fun keepTicking() {
        clock = android.os.SystemClock.elapsedRealtime()
        if (planTicking || !needsTicks()) return
        planTicking = true
        main.postDelayed(planTick, 1000)
    }

    private fun needsTicks() = planRun != null || reminder > 0 || focus != null

    /** The focus ring (module 57): the block running, and Done? once it ended. */
    var focus: dev.projectcontrol.deck.ui.FocusRun? by mutableStateOf(null)
        private set
    var focusAsk by mutableStateOf(false)
        private set

    fun startFocus(minutes: Int) {
        focusAsk = false
        focus = dev.projectcontrol.deck.ui.FocusRun(minutes, android.os.SystemClock.elapsedRealtime())
        sendDeskSign("Focus")
        keepTicking()
    }

    /** The desk sign follows focus blocks (module 57): a choice on the focus page, kept here. */
    var signFollows: Boolean by mutableStateOf(store.signFollows)
        private set

    fun chooseSignFollows(on: Boolean) {
        signFollows = on
        store.signFollows = on
    }

    /** Tell the PC the desk sign phones' sign; quiet unless it went wrong. */
    fun putUpSign(sign: String) = sendDeskSign(sign, always = true)

    private fun sendDeskSign(sign: String, always: Boolean = false) {
        if (!signFollows && !always) return
        connection?.send(
            JsonObject(
                mapOf(
                    "type" to JsonPrimitive("desk_sign"),
                    "sign" to JsonPrimitive(sign),
                    "id" to JsonPrimitive((nextId++).toString()),
                ),
            ),
        )
    }

    fun takeBreak() {
        focusAsk = false
        focus = dev.projectcontrol.deck.ui.FocusRun(dev.projectcontrol.deck.ui.BREAK_MINUTES, android.os.SystemClock.elapsedRealtime(), isBreak = true)
        keepTicking()
    }

    fun stopFocus() {
        if (focus?.isBreak == false) sendDeskSign("Free")
        focusAsk = false
        focus = null
    }

    /** The plan lives on the PC (0.62.0), so every phone and plan key agrees. */
    fun changePlan(parts: List<dev.projectcontrol.deck.ui.Part>) {
        plan = parts
        store.plan = dev.projectcontrol.deck.ui.encodePlan(parts)
        sendPlan(parts)
    }

    private fun sendPlan(parts: List<dev.projectcontrol.deck.ui.Part>) {
        val json = kotlinx.serialization.json.Json.parseToJsonElement(dev.projectcontrol.deck.ui.encodePlan(parts))
        send(buildJsonObject { put("type", "plan"); put("parts", json) })
    }

    /** The PC's plan, from the deck. A plan made on this phone before the PC kept one goes to the PC once. */
    private fun followPlan(parts: kotlinx.serialization.json.JsonArray?) {
        val fromPc = dev.projectcontrol.deck.ui.decodePlan(parts?.toString())
        if (fromPc.isEmpty() && plan.isNotEmpty() && !store.planSent) {
            store.planSent = true
            sendPlan(plan)
            return
        }
        store.planSent = true
        plan = fromPc
        store.plan = dev.projectcontrol.deck.ui.encodePlan(fromPc)
    }

    /** The part the PC says runs, timed on this phone's clock from how long it has run. */
    private fun followPlanRun(run: JsonObject?) {
        val index = (run?.get("index") as? JsonPrimitive)?.intOrNull
        val gone = (run?.get("for") as? JsonPrimitive)?.longOrNull
        if (index == null || gone == null) {
            planRun = null
            return
        }
        val startedAt = android.os.SystemClock.elapsedRealtime() - gone
        val before = planRun
        // The same part: keep the start it had, unless the PC's says otherwise by more than a moment
        if (before == null || before.index != index || kotlin.math.abs(before.startedAt - startedAt) > 1500) {
            planRun = dev.projectcontrol.deck.ui.PlanRun(index, startedAt)
        }
    }

    fun startPlan() {
        if (plan.isEmpty()) return
        send(buildJsonObject { put("type", "plan_start") })
    }

    fun nextPart() {
        send(buildJsonObject { put("type", "plan_next") })
    }

    fun stopPlan() {
        send(buildJsonObject { put("type", "plan_stop") })
    }

    fun chooseReminder(every: Int) {
        reminder = every
        store.reminder = every
        remindingSince = android.os.SystemClock.elapsedRealtime()
        keepTicking()
    }

    /** Preview's transition: OBS's own list; shown chosen once OBS says it changed. */
    fun chooseTransition(name: String) = send(buildJsonObject { put("type", "transition"); put("name", name) })

    /** Break: the scene on air before it, so I'm back can put it back. A break key's
     *  break is the PC's: its scene comes from the state. */
    private var ownBreakFrom: String? by mutableStateOf(null)
    val breakFrom: String?
        get() = (state?.get("breakFrom") as? JsonPrimitive)?.contentOrNull ?: ownBreakFrom

    fun planBreak() {
        val brb = dev.projectcontrol.deck.ui.breakScene(dev.projectcontrol.deck.ui.obsScenes(state)) ?: return
        val onAir = (state?.get("scene") as? JsonPrimitive)?.contentOrNull ?: return
        if (onAir == brb) return
        ownBreakFrom = onAir
        putSceneOnAir(brb)
    }

    fun planBack() {
        if ((state?.get("breakFrom") as? JsonPrimitive)?.contentOrNull != null) {
            send(buildJsonObject { put("type", "break") })
        } else {
            ownBreakFrom?.let(::putSceneOnAir)
        }
        ownBreakFrom = null
    }

    /** The plan's scene goes on air through OBS; the deck shows it once OBS says so. */
    private fun putSceneOnAir(scene: String) {
        send(buildJsonObject { put("type", "scene"); put("scene", scene) })
    }

    /** First time on the phone: the card shown now, or null once done or skipped. */
    var tourStep: Int? by mutableStateOf(if (store.tourDone) null else 0)
        private set

    fun tourNext() {
        tourStep = tourStep?.let { dev.projectcontrol.deck.ui.nextTourStep(it) }
        if (tourStep == null) store.tourDone = true
    }

    fun tourSkip() {
        tourStep = null
        store.tourDone = true
    }

    fun previewFirst(on: Boolean) {
        send(buildJsonObject { put("type", "preview_first"); put("on", on) })
    }

    fun putInPreview(scene: String) {
        send(buildJsonObject { put("type", "preview_scene"); put("scene", scene) })
    }

    fun putOnAir() {
        send(buildJsonObject { put("type", "on_air") })
    }

    fun stop() {
        openPreview(false)
        // The plan's timer is this phone's own: its time runs on, and the ticks start
        // again with the next state from the PC
        planTicking = false
        numbersRunning = false // the screen still wants them: they start again with the next state
        numbers = null
        followChat(null, null, null)
        quietIds.clear()
        presses.clear() // the keys say Waiting for PC now
        keyWords = emptyMap()
        main.removeCallbacksAndMessages(null)
        answers.clear() // a new link never answers the old one's messages
        // Nothing is counting or waiting any more: back to the check, never a guess
        if (goLive != dev.projectcontrol.deck.ui.GoLive.Checking) goLive = dev.projectcontrol.deck.ui.GoLive.Checking
        // Panic's answer can't come on a new link: the sheet would wait for ever. The bar's
        // Undo still follows the PC's own state when the link is back.
        closePanic()
        connection?.close()
        connection = null
    }

    private var pendingHosts: Pair<List<String>, Int>? = null

    /** What to do with the answer to a message, by its id. */
    private val answers = mutableMapOf<String, (JsonObject) -> Unit>()

    /** `false` when the PC can't be reached: then nothing was sent. */
    /** Each tap's time to the PC's answer, for its test report (plan 8.14). */
    private val tapTimes = dev.projectcontrol.deck.model.TapTimes()

    private fun send(message: JsonObject, answer: ((JsonObject) -> Unit)? = null): Boolean {
        val id = (nextId++).toString()
        val withId = tapTimes.onto(JsonObject(message + ("id" to JsonPrimitive(id))))
        if (connection?.send(withId) != true) {
            note("Waiting for PC")
            return false
        }
        tapTimes.sent(withId)
        if ((message["type"] as? JsonPrimitive)?.contentOrNull in setOf("panic", "undo")) safetyIds += id
        if ((message["type"] as? JsonPrimitive)?.contentOrNull == "press") tapIds += id
        if (answer != null) answers[id] = answer
        return true
    }

    private fun connect(hosts: List<String>, port: Int, fingerprint: String, start: Start, pcName: String) {
        stop()
        logStep("Connecting to the PC")
        screen = Screen.Reaching(pcName)
        connection = Connection(hosts, port, fingerprint, start) { update -> main.post { heard(update, start) } }.also { it.open() }
    }

    private fun heard(update: LinkUpdate, start: Start) {
        when (update) {
            is LinkUpdate.Down -> {
                if (leaving) return left()
                val saved = store.load()
                val pairAgain = update.reason.startsWith("This isn't your PC")
                logStep("Link down: ${update.reason}")
                screen = Screen.Problem(update.reason, canRetry = saved != null && !pairAgain)
                if (saved == null || pairAgain) return
                // The router may have given the PC a new address: look it up by its
                // fingerprint, keep the new address, and try again; otherwise every 3 s
                val search = finder ?: return run { main.postDelayed({ start() }, 3000) }
                search.find(saved.pairing.fingerprint) { found ->
                    if (found != null && (found.first !in saved.hosts || found.second != saved.port)) {
                        store.save(saved.copy(hosts = listOf(found.first) + saved.hosts, port = found.second))
                        start()
                    } else {
                        main.postDelayed({ start() }, 3000)
                    }
                }
            }
            is LinkUpdate.Heard -> when (val event = update.event) {
                is Event.Paired -> {
                    val (hosts, port) = pendingHosts ?: return
                    store.save(Saved(event.pairing, hosts, port))
                }
                is Event.SignedIn -> {
                    logStep("Connected")
                    screen = Screen.Live
                    sendHealth()
                }
                is Event.Code -> screen = Screen.Code(event.digits, pairingWith)
                is Event.Refused -> {
                    if (leaving) return left()
                    val refusal = event.refusal
                    logStep("The PC said no: ${refusal.text}")
                    if (refusal.pairAgain) store.forget()
                    if (!refusal.keepsLink) screen = Screen.Problem(refusal.text, canRetry = !refusal.pairAgain && !refusal.update)
                }
                is Event.FromPc -> fromPc(event.message)
                is Event.Send -> Unit
            }
        }
    }

    private fun fromPc(message: JsonObject) {
        when ((message["type"] as? JsonPrimitive)?.contentOrNull) {
            "deck" -> {
                deck = readDeck(message)
                panicAskFirst = (message["panicAskFirst"] as? JsonPrimitive)?.contentOrNull == "true"
                dev.projectcontrol.deck.ui.Midnight.follow(message["look"] as? JsonObject)
                if (windowShown) followChat(deck?.twitch, deck?.youtube, deck?.kick)
                followPlan(message["plan"] as? kotlinx.serialization.json.JsonArray)
            }
            "state" -> {
                state = message
                followPlanRun(message["planRun"] as? JsonObject)
                keepNumbersComing()
                keepTicking()
                val live = dev.projectcontrol.deck.ui.onAir(message, false) || dev.projectcontrol.deck.ui.onAir(message, true)
                if (wasLive && !live) {
                    chatPinned = null
                    chatHidden = emptyList()
                }
                wasLive = live
                // On air only once OBS says the stream started
                if (goLive == dev.projectcontrol.deck.ui.GoLive.Starting && dev.projectcontrol.deck.ui.onAir(message, checkVertical)) {
                    closeCheck() // the top line and the keys' red frames say it's on air: no note
                }
            }
            "key_picture" -> dev.projectcontrol.deck.ui.KeyPictures.add(
                (message["id"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
                (message["png"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
            )
            "sounds" -> sounds = (message["sounds"] as? kotlinx.serialization.json.JsonArray).orEmpty().mapNotNull { item ->
                val sound = item as? JsonObject ?: return@mapNotNull null
                val id = (sound["id"] as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
                dev.projectcontrol.deck.ui.BoardSound(
                    id,
                    (sound["name"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
                    (sound["group"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
                )
            }
            "alert" -> {
                val kind = (message["kind"] as? JsonPrimitive)?.contentOrNull ?: return
                val words = (message["text"] as? JsonPrimitive)?.contentOrNull.orEmpty()
                if (kind !in alerts) buzz()
                alerts = alerts + (kind to words)
                if (kind == "mic_guard") guardApp = (message["app"] as? JsonPrimitive)?.contentOrNull?.take(40)
            }
            // "Your voice right now" while Mic Guard warns: a level only
            "voice" -> voiceDb = (message["db"] as? JsonPrimitive)?.contentOrNull?.toFloatOrNull()
            "job" -> dev.projectcontrol.deck.model.phoneJobOf(message)?.let(::takeJob)
            // This phone's name as the PC keeps it, on sign-in and when renamed on the PC
            // The PC times how fast this phone answers; about once a minute it hears how
            // the phone is (battery, network) too
            "ping" -> {
                val t = message["t"] ?: return
                connection?.send(JsonObject(mapOf("type" to JsonPrimitive("pong"), "t" to t, "id" to JsonPrimitive((nextId++).toString()))))
                if (android.os.SystemClock.elapsedRealtime() - healthSentAt > 60_000) sendHealth()
            }
            "effects" -> (message["effects"] as? JsonPrimitive)?.contentOrNull?.let { picked ->
                dev.projectcontrol.deck.ui.Effects.entries.firstOrNull { it.words == picked }?.let(::chooseEffects)
            }
            "identify" -> (message["name"] as? JsonPrimitive)?.contentOrNull?.ifBlank { null }?.let { name ->
                identifying = name.take(60)
                buzz()
            }
            "you" -> (message["name"] as? JsonPrimitive)?.contentOrNull?.ifBlank { null }?.let { name ->
                phoneLabel = name
                store.phoneLabel = name
            }
            "alert_clear" -> {
                val kind = (message["kind"] as? JsonPrimitive)?.contentOrNull ?: return
                alerts = alerts - kind
                if (kind == "mic_guard") {
                    guardApp = null
                    voiceDb = null
                }
            }
            "ack" -> {
                (message["id"] as? JsonPrimitive)?.contentOrNull?.let { answers.remove(it) }?.invoke(message)
                // A picture's answer never toasts: the page shows it, about every 2 s
                if ((message["id"] as? JsonPrimitive)?.contentOrNull?.let { quietIds.remove(it) } == true) return
                val lines = (message["check"] as? kotlinx.serialization.json.JsonArray)?.mapNotNull { readCheck(it) }
                if (lines != null) {
                    check = lines.filter { !it.ok }
                    passed = (message["passed"] as? kotlinx.serialization.json.JsonArray).orEmpty()
                        .mapNotNull { (it as? JsonPrimitive)?.contentOrNull }
                    checkOpen = true
                }
                val said = (message["toast"] as? JsonPrimitive)?.contentOrNull
                    ?: (message["text"] as? JsonPrimitive)?.contentOrNull
                val safety = (message["id"] as? JsonPrimitive)?.contentOrNull?.let { safetyIds.remove(it) } == true
                val worked = (message["ok"] as? JsonPrimitive)?.booleanOrNull == true
                val tap = (message["id"] as? JsonPrimitive)?.contentOrNull?.let { tapIds.remove(it) } == true
                if (tap && options.buzz) answered(worked)
                // A tap that worked shows on the key (its light, or Done): no note over the deck
                if (tap && worked) return
                holdableToast = if (worked && !safety) said else null
                note(said)
            }
        }
    }

    private fun phoneName(): String =
        listOf(Build.MANUFACTURER, Build.MODEL).filter { it.isNotBlank() }.distinct().joinToString(" ").ifBlank { "Phone" }
}

/** One line of the check before going live, as the PC sends it (pc/core/src/precheck.rs). */
data class CheckLine(val id: String, val ok: Boolean, val words: String, val fix: String?, val fixWords: String?)

private fun readCheck(item: kotlinx.serialization.json.JsonElement): CheckLine? {
    val line = item as? JsonObject ?: return null
    fun text(name: String) = (line[name] as? JsonPrimitive)?.contentOrNull
    return CheckLine(
        id = text("id") ?: return null,
        ok = text("ok") == "true",
        words = text("words").orEmpty(),
        fix = text("fix"),
        fixWords = text("fixWords"),
    )
}

/** A picture from OBS ("data:image/jpg;base64,…") as something Compose can draw, or null. */
private fun decodePicture(data: String): androidx.compose.ui.graphics.ImageBitmap? = runCatching {
    val bytes = android.util.Base64.decode(data.substringAfter("base64,"), android.util.Base64.DEFAULT)
    android.graphics.BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
}.getOrNull()
