// This phone's own choices (plan 5.23): Look's choices, the jobs the PC gives it, the
// welcome and tour, and its name on the PC. Each is kept on this phone.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.model.PhoneJob
import dev.projectcontrol.deck.ui.Effects
import dev.projectcontrol.deck.ui.JOB_SCREENS
import dev.projectcontrol.deck.ui.KeySize
import dev.projectcontrol.deck.ui.Language
import dev.projectcontrol.deck.ui.PageLayout
import dev.projectcontrol.deck.ui.PhoneOptions
import dev.projectcontrol.deck.ui.decodeLayouts
import dev.projectcontrol.deck.ui.decodeOptions
import dev.projectcontrol.deck.ui.effectsOn
import dev.projectcontrol.deck.ui.encodeLayouts
import dev.projectcontrol.deck.ui.encodeOptions
import dev.projectcontrol.deck.ui.nextTourStep
import dev.projectcontrol.deck.ui.phoneNameToSend
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

class Choices(
    private val keep: PhoneKeep,
    private val outbox: Outbox,
    /** The phone's own name ("Pixel 8"), until it gives itself another. */
    private val phoneName: String,
    /** The language the phone itself is set to ("hi"), used until one is picked here. */
    phoneSpeaks: String = "",
    /** Effects changed: the PC hears it with the phone's health. */
    private val effectsChanged: () -> Unit = {},
) {
    var keySize: KeySize by mutableStateOf(KeySize.entries.firstOrNull { it.name == keep.keySize } ?: KeySize.Medium)
        private set
    /** Look › Language: the words this phone shows. */
    var language: Language by mutableStateOf(Language.entries.firstOrNull { it.name == keep.language } ?: Language.of(phoneSpeaks))
        private set
    /** Look › Effects: Auto, Full or Light. */
    var effects: Effects by mutableStateOf(Effects.entries.firstOrNull { it.name == keep.effects } ?: Effects.Auto)
        private set
    /** Look: text size in percent, 100 to 200. */
    var textSize: Int by mutableStateOf(keep.textSize.coerceIn(100, 200))
        private set
    /** Look: Panic at the left end of the bar instead of the right. */
    var panicLeft: Boolean by mutableStateOf(keep.panicLeft)
        private set
    /** Look › This phone: buzz, upright, bars, screen on, dim. */
    var options: PhoneOptions by mutableStateOf(decodeOptions(keep.options))
        private set
    /** Look › Pages on this phone: each deck's order and hidden pages, by deck id. */
    var pageLayouts: Map<String, PageLayout> by mutableStateOf(decodeLayouts(keep.pageLayouts))
        private set

    fun chooseKeySize(size: KeySize) {
        keySize = size
        keep.keySize = size.name
    }

    fun chooseLanguage(choice: Language) {
        language = choice
        keep.language = choice.name
    }

    fun chooseEffects(choice: Effects) {
        effects = choice
        keep.effects = choice.name
        effectsChanged()
    }

    fun chooseTextSize(size: Int) {
        textSize = size.coerceIn(100, 200)
        keep.textSize = textSize
    }

    fun choosePanicLeft(left: Boolean) {
        panicLeft = left
        keep.panicLeft = left
    }

    fun chooseOptions(choice: PhoneOptions) {
        options = choice
        keep.options = encodeOptions(choice)
    }

    fun choosePageLayout(deckId: String, layout: PageLayout) {
        pageLayouts = pageLayouts + (deckId to layout)
        keep.pageLayouts = encodeLayouts(pageLayouts)
    }

    /** Tally: the scene this phone watches. */
    var tallyScene: String? by mutableStateOf(keep.tallyScene)
        private set
    /** The desk sign this phone shows (kept on this phone), or none. */
    var deskSign: String? by mutableStateOf(keep.deskSign)
        private set
    /** Clock or Helper: the whole screen, until Deck is tapped. */
    var jobScreen: String? by mutableStateOf(keep.jobScreen?.takeIf { it in JOB_SCREENS })
        private set
    /** The PC's job wants chat open (true) or closed (false); null once the deck took it. */
    var jobChat: Boolean? by mutableStateOf(null)
        private set
    /** Identify: the name to show big for a moment, or none. */
    var identifying: String? by mutableStateOf(null)
        private set

    fun chooseTally(scene: String?) {
        tallyScene = scene
        keep.tallyScene = scene
    }

    fun chooseDeskSign(sign: String?) {
        deskSign = sign
        keep.deskSign = sign
    }

    fun chooseJobScreen(job: String?) {
        jobScreen = job?.takeIf { it in JOB_SCREENS }
        keep.jobScreen = jobScreen
    }

    fun jobChatTaken() {
        jobChat = null
    }

    fun identify(name: String) {
        identifying = name.take(60)
    }

    fun identified() {
        identifying = null
    }

    /** The PC picked this phone's job: it shows that, as if picked here. */
    fun takeJob(job: PhoneJob) {
        chooseJobScreen(
            when (job) {
                PhoneJob.Clock -> "clock"
                PhoneJob.Helper -> "helper"
                PhoneJob.Talk -> "talk"
                else -> null
            },
        )
        chooseTally((job as? PhoneJob.Tally)?.scene)
        chooseDeskSign((job as? PhoneJob.Sign)?.words)
        jobChat = job == PhoneJob.Chat
    }

    /** The welcome screen shows once, before the first pairing (plan 6.73). */
    var welcomed: Boolean by mutableStateOf(keep.welcomed)
        private set
    /** First time on the phone: the card shown now, or null once done or skipped. */
    var tourStep: Int? by mutableStateOf(if (keep.tourDone) null else 0)
        private set

    fun welcomeSeen() {
        welcomed = true
        keep.welcomed = true
    }

    fun tourNext() {
        tourStep = tourStep?.let { nextTourStep(it) }
        if (tourStep == null) keep.tourDone = true
    }

    fun tourSkip() {
        tourStep = null
        keep.tourDone = true
    }

    /** This phone's name on the PC: the one it last gave itself, or the one it paired with. */
    var phoneLabel: String by mutableStateOf(keep.phoneLabel ?: phoneName)
        private set

    /** Rename this phone on the PC; the name changes here only once the PC says so. */
    fun rename(name: String) {
        val wanted = phoneNameToSend(name) ?: return
        outbox.send(ToPc.RenameMe(wanted)) { answer ->
            if ((answer["ok"] as? JsonPrimitive)?.booleanOrNull == true) {
                // The name as the PC kept it (trimmed, shortened)
                namedByPc((answer["name"] as? JsonPrimitive)?.contentOrNull?.ifBlank { null } ?: wanted)
            }
        }
    }

    /** This phone's name as the PC keeps it, on sign-in and when renamed on the PC. */
    fun namedByPc(name: String) {
        phoneLabel = name
        keep.phoneLabel = name
    }

    /** Unpaired: the phone's own name again. */
    fun forgetName() {
        phoneLabel = phoneName
    }
}

/** This phone's health for its PC: what the phone says about itself, with its Effects; Light
 *  only when Auto picked it for a slow phone or reduced motion. "weak" and "reduced" stay here. */
fun Choices.health(about: JsonObject): ToPc.Health {
    val weak = (about["weak"] as? JsonPrimitive)?.contentOrNull == "true"
    val reduced = (about["reduced"] as? JsonPrimitive)?.contentOrNull == "true"
    val light = effects == Effects.Auto && !effectsOn(effects, weak, reduced)
    // Its id (Auto, Full, Light), not its words: the words changed, the PC reads the id
    return ToPc.Health(about - "weak" - "reduced", effects.name, light)
}
