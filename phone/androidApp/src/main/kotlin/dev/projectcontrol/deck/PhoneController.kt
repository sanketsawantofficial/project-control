// What the phone app is doing: pairing, reaching its PC, or showing the deck. It owns
// the one connection, keeps the pairing, and comes back by itself when the PC does. The
// rest lives in shared code the phone's tests reach (plan 5.23): the deck's state, sounds,
// chat, going live and Panic, Preview, the show's timers, and this phone's own choices.
package dev.projectcontrol.deck

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.Connection
import dev.projectcontrol.deck.link.Event
import dev.projectcontrol.deck.link.LinkUpdate
import dev.projectcontrol.deck.link.NOT_YOUR_PC
import dev.projectcontrol.deck.link.Start
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.link.addressesNow
import dev.projectcontrol.deck.link.readInvite
import dev.projectcontrol.deck.model.readDeck
import dev.projectcontrol.deck.phone.ChatPart
import dev.projectcontrol.deck.phone.Choices
import dev.projectcontrol.deck.phone.DeckPart
import dev.projectcontrol.deck.phone.LivePart
import dev.projectcontrol.deck.phone.Outbox
import dev.projectcontrol.deck.phone.Pace
import dev.projectcontrol.deck.phone.PreviewPart
import dev.projectcontrol.deck.phone.ShowPart
import dev.projectcontrol.deck.phone.SoundsPart
import dev.projectcontrol.deck.phone.health
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** The link went before pairing was done. */
private const val NOT_PAIRED_YET = "The PC closed the link before pairing was done. Scan the QR code again."

class PhoneController(
    private val store: PairingStore,
    private val finder: PcFinder? = null,
    /** A short buzz when Mic Guard warns: the PC never makes a sound (CLAUDE.md). */
    private val buzz: () -> Unit = {},
    /** This phone's own news for its PC: battery, network, versions, a slow phone. */
    private val about: () -> JsonObject = { JsonObject(emptyMap()) },
    /** Look › Buzz when I tap, on the PC's answer to a key (plan 6.86): true when it worked. */
    private val answered: (Boolean) -> Unit = {},
    /** Which of the phone's networks to reach the PC by, first to last (DeckApp). */
    private val routes: () -> List<javax.net.SocketFactory?> = { listOf(null) },
) {
    private val pace: Pace = MainPace()
    private val outbox: Outbox = Outbox { deckPart.note("Waiting for PC") }
    val deckPart: DeckPart = DeckPart(outbox, pace, buzz)
    val soundsPart: SoundsPart = SoundsPart(outbox)
    val chatPart: ChatPart = ChatPart(outbox, pace)
    val livePart: LivePart = LivePart(outbox, pace, store) { deckPart.lastTapVertical }
    val previewPart: PreviewPart = PreviewPart(
        outbox, pace, { deckPart.state }, ::decodePicture, { windowShown }, { connection != null }, { choices.options.scenePictures },
    )
    val showPart: ShowPart = ShowPart(outbox, pace, store, { deckPart.state }, { deckPart.note(it) }, buzz) {
        // The phone's own clock and time zone (java.time needs Android 8; this app starts at 6)
        java.util.Calendar.getInstance().let {
            it.get(java.util.Calendar.HOUR_OF_DAY) * 60 + it.get(java.util.Calendar.MINUTE)
        }
    }
    val choices: Choices = Choices(store, outbox, phoneName(), java.util.Locale.getDefault().language, ::sendHealth)

    /** A timer key's list (final design): its countdown for the length picked. */
    fun startTimer(key: String, minutes: Int) {
        outbox.send(dev.projectcontrol.deck.link.ToPc.Timer(key, minutes))
    }

    /** The talk timer's slide buttons (final design, "Phone: talk timer"). */
    fun present(which: String) {
        outbox.send(dev.projectcontrol.deck.link.ToPc.Present(which))
    }

    /** The talk timer's buzz at 5 minutes left and at the end. */
    fun talkBuzz() = buzz()

    /** The tablet's Mic and camera (final design, "Tablet: Meetings"). */
    fun callBoth() {
        outbox.send(dev.projectcontrol.deck.link.ToPc.CallBoth)
    }

    /** The mode banner's Stay on (final design): the mode before, by id, or "" for none. */
    fun stayInMode(id: String) {
        outbox.sendQuietly(dev.projectcontrol.deck.link.ToPc.Mode(id))
    }

    var screen: Screen by mutableStateOf(Screen.Unpaired)
        private set

    /** This phone's own log (plan 6.74): connects, drops and problems only. */
    val log = dev.projectcontrol.deck.ui.PhoneLog()

    // Snapshot state, so the home screen widget hears when the link goes
    private var connection: Connection? by mutableStateOf(null)
    /** Counts connections, so an answer that comes late (the PC found again, say) can't
     *  close the one that is up by then. */
    private var attempt = 0
    private var healthSentAt = 0L
    /** This link's first state came: what the last one said may be hours old. */
    private var heardState = false
    private var pendingHosts: Pair<List<String>, Int>? = null
    private var pairingWith = ""
    /** Unpairing from this phone: the PC lets it go, then this phone forgets the PC. */
    private var leaving = false

    /** Tell the PC how this phone is (Phones and Home there). Quiet: never a toast. */
    private fun sendHealth() {
        if (outbox.sendQuietly(choices.health(about()), timed = true)) healthSentAt = pace.now()
    }

    /** The window is on screen. Work only the window shows (Preview's pictures, number
     *  keys, chat) runs only then, even while the link stays open for the notification. */
    var windowShown = false
        private set

    fun windowOpened() {
        windowShown = true
        previewPart.windowOpened()
        deckPart.deck?.let { chatPart.follow(it.twitch, it.youtube, it.kick) }
    }

    fun windowClosed() {
        windowShown = false
        previewPart.windowClosed()
        chatPart.follow(null, null, null)
    }

    /** Reach the PC unless the link is already up or on its way (it outlives the window
     *  while live, for the notification and the tiles). */
    fun startIfNeeded() {
        if (connection == null) start()
    }

    /** Connected to the PC now: signed in, the link up. */
    val connected: Boolean get() = connection != null && screen == Screen.Live

    /** This phone has a PC to reach. */
    val paired: Boolean get() = connected || store.hasPc

    /** The keys the widget shows: the deck's now, or the last ones known; null before the first. */
    fun widgetKeys(): List<Pair<String, String>>? =
        if (connected && deckPart.deck != null) dev.projectcontrol.deck.ui.widgetKeys(deckPart.deck).map { it.id to it.label }.also { if (it != store.widgetKeys) store.widgetKeys = it }
        else store.widgetKeys

    /** On its way to the PC, for a watch that waits. */
    val reaching: Boolean get() = connection != null && !connected && (screen is Screen.Reaching || (screen as? Screen.Problem)?.trying == true)

    private val outside = android.os.Handler(android.os.Looper.getMainLooper())
    private val letGo = Runnable { if (!windowShown && !LinkService.holdsLink) stop() }

    private fun lingerFor(ms: Long) {
        outside.removeCallbacks(letGo)
        outside.postDelayed(letGo, ms)
    }

    /**
     * A tap from a widget or a tile. With the app closed the link is closed too: reach the
     * PC, do it, and let the link go again half a minute later. `failed` when there's no PC
     * to reach, or it doesn't answer in time.
     */
    fun reach(failed: () -> Unit, act: () -> Unit) {
        fun ready() = connected && heardState && deckPart.deck != null
        if (ready()) {
            act()
            // Another press while the link is open only for the last one: it stays a while longer
            if (!windowShown) lingerFor(dev.projectcontrol.deck.ui.REACHED_STAYS_MS)
            return
        }
        if (!store.hasPc) return failed()
        startIfNeeded()
        outside.removeCallbacks(letGo)
        val until = android.os.SystemClock.elapsedRealtime() + dev.projectcontrol.deck.ui.REACH_MS
        outside.post(object : Runnable {
            override fun run() {
                val here = ready()
                if (!here && android.os.SystemClock.elapsedRealtime() < until) {
                    outside.postDelayed(this, 50)
                    return
                }
                if (here) act() else failed()
                lingerFor(if (here) dev.projectcontrol.deck.ui.REACHED_STAYS_MS else 0)
            }
        })
    }

    /** A tile or the notification: `clip` or `mute_everywhere`, nothing else (the PC
     *  refuses any other). The PC's answer goes to `answered`. */
    fun quick(what: String, answered: (String) -> Unit = {}) {
        val sent = outbox.send(ToPc.Quick(what)) { answer ->
            answered((answer["toast"] as? JsonPrimitive)?.contentOrNull.orEmpty())
        }
        if (!sent) answered("Not connected")
    }

    /** Chat's held Draw (plan 7.8): the PC draws, and says who won or why it couldn't. */
    fun giveawayDraw() {
        val sent = outbox.send(ToPc.Giveaway("draw")) { answer ->
            (answer["toast"] as? JsonPrimitive)?.contentOrNull?.ifBlank { null }?.let(deckPart::note)
        }
        if (!sent) deckPart.note("Not connected")
    }

    /** The Panic tile: the app opens on the question, never straight to Panic. */
    fun askPanic() = reach({}) { livePart.askingPanic = true }

    fun start() {
        val saved = store.load() ?: return run { screen = Screen.Unpaired }
        connect(saved.hosts, saved.port, saved.pairing.fingerprint, Start.SignIn(saved.pairing), saved.pairing.pcName)
    }

    /** The QR code's text, from the scanner. */
    fun scanned(text: String) {
        val invite = readInvite(text)
            ?: return run { screen = Screen.Problem("That QR code isn't from your PC app. Open Phones, Add a phone on the PC and scan that.", false, store.load() != null) }
        pendingHosts = invite.hosts to invite.port
        connect(invite.hosts, invite.port, invite.fingerprint, Start.WithTicket(invite.ticket, phoneName()), invite.pcName)
    }

    /** Pairing without the camera: list the PCs on the Wi-Fi. */
    fun lookForPcs() {
        val search = finder ?: return
        stop()
        screen = Screen.Looking
        val turn = ++looking
        // Cancelled, or another search started since: this answer is no longer wanted
        search.list { pcs -> if (turn == looking && screen == Screen.Looking) screen = Screen.Choosing(pcs) }
    }

    /** Counts searches for the PC, so only the last one's answer shows. */
    private var looking = 0

    /** The person picked their PC: both screens will show the same six digits. */
    fun pairWith(pc: FoundPc) {
        val nonce = ByteArray(16).also { java.security.SecureRandom().nextBytes(it) }
        pendingHosts = pc.hosts to pc.port
        pairingWith = pc.name
        connect(pc.hosts, pc.port, pc.fingerprint, Start.WithNumbers(phoneName(), nonce), pc.name)
    }

    fun unpair() {
        leaving = true
        // The PC can't hear it now: this phone forgets anyway; the PC still lists it until
        // it's removed there (Phones)
        if (!outbox.send(ToPc.ForgetMe)) return left()
        pace.later(2000) { if (leaving) left() }
    }

    private fun left() {
        leaving = false
        pairAgain()
        choices.forgetName()
    }

    /** The welcome screen shows once, before the first pairing (plan 6.73). */
    fun welcome() = choices.welcomeSeen()

    /** Skip for now: look at an example deck; Pair with your PC comes back here, and so does
     *  Cancel while looking for the PC. */
    fun skipPairing() {
        if (screen == Screen.Unpaired) screen = Screen.Sample
    }

    fun backToPairing() {
        if (screen == Screen.Sample || screen == Screen.Looking) screen = Screen.Unpaired
    }

    fun pairAgain() {
        stop()
        store.forget()
        deckPart.forget()
        screen = Screen.Unpaired
    }

    fun stop() {
        previewPart.linkGone()
        showPart.linkGone()
        chatPart.follow(null, null, null)
        deckPart.linkGone()
        pace.cancelAll()
        outbox.linkGone()
        livePart.linkGone()
        outbox.link = null
        attempt++
        connection?.close()
        connection = null
    }

    /** The Wi-Fi is back: try the PC now, not at the next turn. */
    fun networkBack() {
        if (connection != null && (screen as? Screen.Problem)?.canRetry == true) start()
    }

    private fun connect(hosts: List<String>, port: Int, fingerprint: String, start: Start, pcName: String) {
        stop()
        log.step("Connecting to the PC")
        // With a deck on screen it stays there while each try runs: a page of its own every
        // few seconds, and back, read as a fault (hand test, 23 Dec)
        val lost = (screen as? Screen.Problem)?.takeIf { it.canRetry && deckPart.deck != null }
        screen = lost?.copy(trying = true) ?: Screen.Reaching(pcName, known = start is Start.SignIn)
        heardState = false
        val mine = attempt
        val link = Connection(hosts, port, fingerprint, start, routes()) { update -> pace.later(0) { if (mine == attempt) heard(update) } }
        connection = link
        outbox.link = link::send
        link.open()
    }

    private fun heard(update: LinkUpdate) {
        when (update) {
            is LinkUpdate.Down -> linkDown(update.reason)
            is LinkUpdate.Heard -> when (val event = update.event) {
                is Event.Paired -> {
                    val (hosts, port) = pendingHosts ?: return
                    store.save(Saved(event.pairing, addressesNow(listOfNotNull(connection?.answered), hosts), port))
                }
                is Event.SignedIn -> {
                    log.step("Connected")
                    screen = Screen.Live
                    answeredAt(connection?.answered)
                    sendHealth()
                }
                is Event.Code -> screen = Screen.Code(event.digits, pairingWith)
                is Event.Refused -> {
                    if (leaving) return left()
                    val refusal = event.refusal
                    log.step("The PC said no: ${refusal.text}")
                    if (refusal.pairAgain) store.forget()
                    if (!refusal.keepsLink) {
                        val paired = store.load() != null
                        screen = Screen.Problem(refusal.text, canRetry = paired && refusal.canRetry, paired = paired, answered = true)
                    }
                }
                is Event.FromPc -> fromPc(event.message)
                is Event.Send -> Unit
            }
        }
    }

    /** The address that answered goes first: one that never does (a cable that's out, a
     *  virtual network on the PC) cost 5 seconds at every start. */
    private fun answeredAt(host: String?) {
        val saved = store.load() ?: return
        val hosts = addressesNow(listOfNotNull(host), saved.hosts)
        if (hosts != saved.hosts) store.save(saved.copy(hosts = hosts))
    }

    private fun linkDown(reason: String) {
        if (leaving) return left()
        val saved = store.load()
        val stranger = reason == NOT_YOUR_PC
        log.step("Link down: $reason")
        // Not paired yet: nothing here tries again by itself, so it doesn't say so
        val words = if (saved == null && !stranger && !reason.startsWith("Can't reach")) NOT_PAIRED_YET else reason
        screen = Screen.Problem(words, canRetry = saved != null && !stranger, paired = saved != null, stranger = stranger)
        if (saved == null) return
        // The router may have given the PC a new address (and its old one to another PC with
        // this app): look it up by its fingerprint. Found, wherever it is: it's on, so try at
        // once. Not found: again in 3 s, unless another PC answered in its place
        val mine = attempt
        val search = finder ?: return if (stranger) Unit else pace.later(3000) { start() }
        search.find(saved.pairing.fingerprint) { found ->
            if (mine != attempt) return@find
            if (found != null) {
                store.save(saved.copy(hosts = addressesNow(found.first, saved.hosts), port = found.second))
                // A PC that is there but turned this phone away just now gets a moment
                pace.later(if (saved.hosts.firstOrNull() in found.first) 1000 else 0) { start() }
            } else if (!stranger) {
                pace.later(3000) { start() }
            }
        }
    }

    /** The deck as the PC last sent it, for the next time the app opens. */
    private fun keep(deck: JsonObject) {
        val words = deck.toString()
        if (words.length <= LAST_DECK_MOST && words != store.lastDeck) store.lastDeck = words
    }

    init {
        // Opened again: the last deck and its look at once, dimmed until the PC answers
        val last = store.takeIf { it.hasPc }?.lastDeck?.let { runCatching { kotlinx.serialization.json.Json.parseToJsonElement(it) as? JsonObject }.getOrNull() }
        if (last != null) {
            deckPart.deck = readDeck(last)
            dev.projectcontrol.deck.ui.Midnight.follow(last["look"] as? JsonObject)
        }
    }

    private fun fromPc(message: JsonObject) {
        fun text(name: String) = (message[name] as? JsonPrimitive)?.contentOrNull
        when (text("type")) {
            "deck" -> {
                val deck = readDeck(message)
                deckPart.deck = deck
                livePart.panicAskFirst = text("panicAskFirst") == "true"
                dev.projectcontrol.deck.ui.Midnight.follow(message["look"] as? JsonObject)
                keep(message)
                chatPart.onPc = text("chatOnPc") == "true"
                if (windowShown) chatPart.follow(deck?.twitch, deck?.youtube, deck?.kick)
                showPart.followPlan(message["plan"] as? JsonArray)
            }
            "state" -> {
                deckPart.state = message
                heardState = true
                showPart.followPlanRun(message["planRun"] as? JsonObject)
                previewPart.keepNumbersComing()
                showPart.keepTicking()
                chatPart.heardLive(dev.projectcontrol.deck.ui.onAir(message, false) || dev.projectcontrol.deck.ui.onAir(message, true))
                livePart.heardState(message)
            }
            "key_picture" -> dev.projectcontrol.deck.ui.KeyPictures.add(
                text("id").orEmpty(),
                text("png").orEmpty(),
                frames = text("frames")?.toIntOrNull() ?: 1,
                ms = text("ms")?.toIntOrNull() ?: 0,
            )
            "sounds" -> soundsPart.heard(message)
            "alert" -> deckPart.heardAlert(message)
            "alert_clear" -> deckPart.heardAlertClear(message)
            // Show a message: your own words, from a key or a routine on the PC
            "toast" -> text("text")?.ifBlank { null }?.let { words ->
                buzz()
                deckPart.note(words)
            }
            "voice" -> deckPart.heardVoice(message)
            "job" -> dev.projectcontrol.deck.model.phoneJobOf(message)?.let(choices::takeJob)
            // The PC times how fast this phone answers; about once a minute it hears how
            // the phone is (battery, network) too
            "ping" -> {
                val t = message["t"] ?: return
                outbox.sendQuietly(ToPc.Pong(t))
                if (pace.now() - healthSentAt > 60_000) sendHealth()
            }
            "effects" -> text("effects")?.let { picked ->
                dev.projectcontrol.deck.ui.Effects.entries.firstOrNull { it.name == picked || it.words == picked }?.let(choices::chooseEffects)
            }
            "identify" -> text("name")?.ifBlank { null }?.let { name ->
                choices.identify(name)
                buzz()
            }
            // This phone's name as the PC keeps it, on sign-in and when renamed on the PC
            "you" -> text("name")?.ifBlank { null }?.let(choices::namedByPc)
            "ack" -> {
                // A picture's answer never toasts: the page shows it, about every 2 s
                val ack = outbox.ack(message) ?: return
                livePart.heardCheck(message)
                if (ack.tap && choices.options.buzz) answered(ack.worked)
                deckPart.showAnswer(ack)
            }
        }
    }
}

/** A deck longer than this isn't kept for the next start (its keys are names and icons). */
private const val LAST_DECK_MOST = 300_000
