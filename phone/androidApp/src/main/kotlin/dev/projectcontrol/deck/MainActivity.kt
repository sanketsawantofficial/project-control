package dev.projectcontrol.deck

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import dev.projectcontrol.deck.ui.t
import androidx.activity.enableEdgeToEdge
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import dev.projectcontrol.deck.ui.CheckItem
import dev.projectcontrol.deck.ui.CheckScreen
import dev.projectcontrol.deck.ui.PanicAsk
import dev.projectcontrol.deck.ui.PanicSheet
import dev.projectcontrol.deck.ui.ChoiceScreen
import dev.projectcontrol.deck.ui.DeckScreen
import dev.projectcontrol.deck.ui.PairScreen
import dev.projectcontrol.deck.ui.SampleScreen
import dev.projectcontrol.deck.ui.TallyScreen
import dev.projectcontrol.deck.ui.tallyState

class MainActivity : ComponentActivity() {
    private lateinit var phone: PhoneController

    private val scanner = registerForActivityResult(ScanContract()) { result ->
        result.contents?.let { phone.scanned(it) }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Light icons on the Midnight background, behind the status and navigation bars
        val bars = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        super.onCreate(savedInstanceState)
        phone = PhoneController(PairingStore(this), PcFinder(this), ::buzz)
        setContent { PhoneApp() }
    }

    override fun onStart() {
        super.onStart()
        phone.start()
    }

    override fun onStop() {
        phone.stop()
        super.onStop()
    }

    /** A weak phone: Android calls it low on memory, or gives apps 128 MB or less. */
    private fun weakPhone(): Boolean {
        val manager = getSystemService(ACTIVITY_SERVICE) as? android.app.ActivityManager ?: return false
        return manager.isLowRamDevice || manager.memoryClass <= 128
    }

    /** The phone's own "remove animations" setting (Accessibility or Developer options). */
    private fun reducedMotion(): Boolean =
        android.provider.Settings.Global.getFloat(contentResolver, android.provider.Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f

    /** One dial step: the lightest tap the phone can give. */
    @Suppress("DEPRECATION")
    private fun tick() {
        val vibrator = getSystemService(VIBRATOR_SERVICE) as? android.os.Vibrator ?: return
        if (android.os.Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(android.os.VibrationEffect.createOneShot(8, 60))
        } else {
            vibrator.vibrate(8)
        }
    }

    @Suppress("DEPRECATION")
    private fun buzz() {
        val vibrator = getSystemService(VIBRATOR_SERVICE) as? android.os.Vibrator ?: return
        if (android.os.Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(android.os.VibrationEffect.createWaveform(longArrayOf(0, 300, 150, 300), -1))
        } else {
            vibrator.vibrate(longArrayOf(0, 300, 150, 300), -1)
        }
    }

    private fun scan() {
        scanner.launch(
            ScanOptions()
                .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
                .setPrompt(dev.projectcontrol.deck.ui.translate("Scan the QR code on your PC: Phones, Add a phone", phone.language))
                .setBeepEnabled(false)
                .setOrientationLocked(false),
        )
    }

    @androidx.compose.runtime.Composable
    private fun PhoneApp() {
        // Look › Text size scales every word on top of the phone's own font size
        val density = androidx.compose.ui.platform.LocalDensity.current
        val scaled = androidx.compose.ui.unit.Density(density.density, density.fontScale * phone.textSize / 100f)
        val moving = dev.projectcontrol.deck.ui.effectsOn(phone.effects, weakPhone(), reducedMotion())
        androidx.compose.runtime.CompositionLocalProvider(
            dev.projectcontrol.deck.ui.LocalLanguage provides phone.language,
            androidx.compose.ui.platform.LocalDensity provides scaled,
            dev.projectcontrol.deck.ui.LocalEffects provides moving,
        ) {
            Screens()
        }
    }

    @androidx.compose.runtime.Composable
    private fun Screens() {
        val name = BuildConfig.APP_NAME
        val deck = phone.deck
        val app: @androidx.compose.runtime.Composable (String) -> String = { words -> t(words).replace("{app}", name) }
        val pc: @androidx.compose.runtime.Composable (String, String) -> String = { words, pcName ->
            t(words).replace("{pc}", pcName.ifBlank { t("your PC") })
        }
        // A tally phone keeps its place by the camera: no link says NO LINK, never Off air
        val tally = phone.tallyScene
        if (tally != null && (phone.screen is Screen.Reaching || phone.screen is Screen.Problem)) {
            TallyScreen(tally, tallyState(tally, null, linked = false)) { phone.chooseTally(null) }
            return
        }
        // The deck stays lit while it's connected, like a real control deck; the phone's own
        // timeout comes back the moment it isn't
        val awake = phone.screen == Screen.Live
        androidx.compose.runtime.DisposableEffect(awake) {
            val flag = android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
            if (awake) window.addFlags(flag) else window.clearFlags(flag)
            onDispose { window.clearFlags(flag) }
        }
        when (val screen = phone.screen) {
            Screen.Unpaired -> PairScreen(
                name, "Pair with your PC",
                app("On your PC, open {app}, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi."),
                "Scan the QR code", ::scan,
                "Pair without the camera", phone::lookForPcs,
                "Skip for now", phone::skipPairing,
            )
            Screen.Sample -> SampleScreen(name, phone::backToPairing)
            Screen.Looking -> PairScreen(name, "Looking for your PC…", app("On the same Wi-Fi, with {app} open."), null, {})
            is Screen.Choosing -> if (screen.pcs.isEmpty()) {
                PairScreen(
                    name, "No PC found",
                    app("Check the PC is on, {app} is open, and both are on the same Wi-Fi. Some routers hide devices from each other: then scan the QR code."),
                    "Look again", phone::lookForPcs, "Scan the QR code", ::scan,
                )
            } else {
                ChoiceScreen(name, "Which PC is yours?", screen.pcs.map { it.name }) { index -> phone.pairWith(screen.pcs[index]) }
            }
            is Screen.Code -> PairScreen(
                name, screen.digits.chunked(3).joinToString(" "),
                pc("Check {pc} shows the same number, then press Yes on the PC. If the numbers differ, press No there: someone else may be asking.", screen.pcName),
                null, {}, "Cancel", phone::pairAgain,
            )
            is Screen.Reaching -> PairScreen(name, pc("Reaching {pc}…", screen.pcName), "This takes a moment.", null, {})
            is Screen.Problem -> PairScreen(
                name, "Not connected", screen.words,
                if (screen.canRetry) "Try again" else "Scan the QR code", if (screen.canRetry) phone::start else ::scan,
                "Pair again", phone::pairAgain,
            )
            Screen.Live -> if (phone.checkOpen) {
                CheckScreen(
                    name, phone.check.map { CheckItem(it.id, it.words, it.fix, it.fixWords) }, phone.passed,
                    phone.goLive, phone.countdown, phone::chooseCountdown,
                    { index -> phone.check.getOrNull(index)?.fix?.let(phone::fix) }, phone::fixSafe,
                    phone::goLiveAnyway, phone::cancelCountdown, phone::closeCheck,
                )
            } else if (phone.askingPanic) {
                PanicAsk(phone::panic, phone::cancelPanic)
            } else if (phone.panicOpen) {
                PanicSheet(phone.panicItems, phone::bringBack, phone::panicAgain, phone::undoAll, phone::closePanic)
            } else if (deck == null) {
                PairScreen(name, "Connected", "Waiting for your deck…", null, {})
            } else {
                DeckScreen(
                    deck, phone.state, onPress = { phone.press(it) }, onSlot = { key, slot -> phone.press(key, slot) }, onPanic = phone::panicTapped, onUndo = phone::undo, toast = phone.toast,
                    alerts = phone.alerts, onMeantIt = phone::meantIt,
                    onGuardUnmute = phone::guardUnmute, onGuardPause = phone::guardPause, onMicSettings = phone::micSettings, onGuardResume = phone::guardResume,
                    clockAt = ::clockAt,
                    onUseDeck = phone::useDeck, onVolume = phone::volume, onMute = phone::mute,
                    keySize = phone.keySize, onKeySize = phone::chooseKeySize,
                    pageLayout = phone.pageLayouts[deck.id] ?: dev.projectcontrol.deck.ui.PageLayout(),
                    onPageLayout = { layout -> phone.choosePageLayout(deck.id, layout) },
                    textSize = phone.textSize, onTextSize = phone::chooseTextSize,
                    panicLeft = phone.panicLeft, onPanicLeft = phone::choosePanicLeft,
                    effects = phone.effects, onEffects = phone::chooseEffects,
                    sounds = phone.sounds, onSound = phone::playSound, onStopSound = phone::stopSound, onSoundTest = phone::soundTest,
                    tallyScene = phone.tallyScene, onTallyScene = phone::chooseTally,
                    deskSign = phone.deskSign, onDeskSign = phone::chooseDeskSign,
                    jobChat = phone.jobChat, onJobChatTaken = phone::jobChatTaken,
                    chat = phone.chat,
                    chatPinned = phone.chatPinned, chatHidden = phone.chatHidden,
                    onChatPin = phone::pinChat, onChatHide = phone::hideChat, onChatUndoHide = phone::undoHideChat,
                    previewOpen = phone.previewOpen, onPreview = phone::openPreview,
                    programPicture = phone.programPicture, previewPicture = phone.previewPicture,
                    onPreviewFirst = phone::previewFirst, onPutInPreview = phone::putInPreview, onAir = phone::putOnAir, onTransition = phone::chooseTransition, keyWords = phone.keyWords,
                    numbers = phone.numbers, onWantNumbers = phone::wantNumbers,
                    tourStep = phone.tourStep, onTourNext = phone::tourNext, onTourSkip = phone::tourSkip,
                    plan = phone.plan, planRun = phone.planRun, clock = phone.clock, reminder = phone.reminder,
                    onPlan = phone::changePlan, onStartPlan = phone::startPlan, onNextPart = phone::nextPart,
                    onStopPlan = phone::stopPlan, onReminder = phone::chooseReminder,
                    breakFrom = phone.breakFrom, onBreak = phone::planBreak, onBack = phone::planBack,
                    focus = phone.focus, focusAsk = phone.focusAsk, onFocus = phone::startFocus,
                    onFocusBreak = phone::takeBreak, onFocusStop = phone::stopFocus,
                    onTick = ::tick,
                    language = phone.language, onLanguage = phone::chooseLanguage, onMic = phone::mic,
                )
            }
        }
    }
}

/** "21:40" on this phone's clock for the PC's seconds since 1970, or null once passed. */
private fun clockAt(seconds: Long): String? {
    val millis = seconds * 1000
    if (millis <= System.currentTimeMillis()) return null
    return java.text.SimpleDateFormat("HH:mm", java.util.Locale.getDefault()).format(java.util.Date(millis))
}
