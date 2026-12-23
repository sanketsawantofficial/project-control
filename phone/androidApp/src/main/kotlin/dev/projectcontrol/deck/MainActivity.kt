package dev.projectcontrol.deck

import android.graphics.Color
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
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
        val typed = result.contents
        if (typed != null) phone.scanned(typed)
        // No camera: the scanner's own screen offers pairing by numbers instead
        else if (result.originalIntent?.getBooleanExtra(ScanActivity.WITHOUT_CAMERA, false) == true) phone.lookForPcs()
    }

    /** IBM Plex, the same type as the PC app and the website (plan 4.19) */
    private fun useOurFonts() {
        dev.projectcontrol.deck.ui.AppFonts.sans = androidx.compose.ui.text.font.FontFamily(
            androidx.compose.ui.text.font.Font(R.font.ibm_plex_sans_regular, androidx.compose.ui.text.font.FontWeight.Normal),
            androidx.compose.ui.text.font.Font(R.font.ibm_plex_sans_medium, androidx.compose.ui.text.font.FontWeight.Medium),
            androidx.compose.ui.text.font.Font(R.font.ibm_plex_sans_semibold, androidx.compose.ui.text.font.FontWeight.SemiBold),
        )
        dev.projectcontrol.deck.ui.AppFonts.mono = androidx.compose.ui.text.font.FontFamily(
            androidx.compose.ui.text.font.Font(R.font.ibm_plex_mono_medium, androidx.compose.ui.text.font.FontWeight.Medium),
        )
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Light icons on the Midnight background, behind the status and navigation bars;
        // PhoneApp turns them dark when the phone shows Light (plan 4.20)
        val bars = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        super.onCreate(savedInstanceState)
        phone = deck.phone // one controller for the window, the notification and the tiles
        useOurFonts()
        // What's new, once after an update (plan 6.94): a first start has nothing to compare
        val store = PairingStore(this)
        updated.value = dev.projectcontrol.deck.ui.updatedFrom(store.seenVersion, BuildConfig.VERSION_NAME, paired = store.load() != null)
        if (store.seenVersion == null) store.seenVersion = BuildConfig.VERSION_NAME
        setContent { PhoneApp() }
    }

    /** Where you are on the deck, kept while Panic's sheet or the check is over it. */
    private val place = dev.projectcontrol.deck.ui.DeckPlace()

    private val updated = androidx.compose.runtime.mutableStateOf<String?>(null)

    private fun updateSeen() {
        PairingStore(this).seenVersion = BuildConfig.VERSION_NAME
        updated.value = null
    }

    /** This phone's own log, through Android's share sheet: sent only where you pick (plan 6.74). */
    /** Call notes (final design, "Tablet: Meetings"): kept while the app runs, never sent anywhere. */
    private val callNotes = androidx.compose.runtime.mutableStateOf("")

    /** Copy the call notes to Android's clipboard. */
    private fun copyText(text: String) {
        val clipboard = getSystemService(android.content.ClipboardManager::class.java) ?: return
        clipboard.setPrimaryClip(android.content.ClipData.newPlainText("Call notes", text))
    }

    private fun shareLog() {
        val text = phone.log.text(BuildConfig.APP_NAME, BuildConfig.VERSION_NAME)
        val send = android.content.Intent(android.content.Intent.ACTION_SEND)
            .setType("text/plain")
            .putExtra(android.content.Intent.EXTRA_SUBJECT, BuildConfig.APP_NAME + " phone log")
            .putExtra(android.content.Intent.EXTRA_TEXT, text)
        runCatching { startActivity(android.content.Intent.createChooser(send, null)) }
    }

    /** Report a problem (plan 10.5), through Android's share sheet: the phone's model and
     *  Android version help to find the cause, and show in the text before it's sent. */
    private fun shareReport(did: String, happened: String, withLog: Boolean) {
        val log = if (withLog) phone.log.text(BuildConfig.APP_NAME, BuildConfig.VERSION_NAME) else null
        val phoneKind = "Android " + android.os.Build.VERSION.RELEASE + ", " + android.os.Build.MODEL
        val report = dev.projectcontrol.deck.ui.problemReport(did, happened, BuildConfig.APP_NAME, BuildConfig.VERSION_NAME, phoneKind, log)
        val send = android.content.Intent(android.content.Intent.ACTION_SEND)
            .setType("text/plain")
            .putExtra(android.content.Intent.EXTRA_SUBJECT, BuildConfig.APP_NAME + " problem report")
            .putExtra(android.content.Intent.EXTRA_TEXT, report)
        runCatching { startActivity(android.content.Intent.createChooser(send, null)) }
    }

    /**
     * USB tethering (plan 6.91): the phone's own switch that makes a small network over the
     * cable. Opens its settings screen, or the network settings when this phone has none.
     */
    private fun openTethering() {
        val tether = android.content.Intent().setClassName("com.android.settings", "com.android.settings.TetherSettings")
        val network = android.content.Intent(android.provider.Settings.ACTION_WIRELESS_SETTINGS)
        runCatching { startActivity(tether) }.onFailure { runCatching { startActivity(network) } }
    }

    private fun openWhatsNew() {
        updateSeen()
        val page = android.net.Uri.parse(BuildConfig.WEBSITE + "/#new")
        runCatching { startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, page)) }
    }

    override fun onStart() {
        super.onStart()
        dev.projectcontrol.deck.ui.PhoneClock.twentyFour = android.text.format.DateFormat.is24HourFormat(this)
        phone.windowOpened()
        phone.startIfNeeded() // while live the link may still be open from before
        val filter = android.content.IntentFilter(android.content.Intent.ACTION_BATTERY_CHANGED)
        registerReceiver(batteryNews, filter)?.let { batteryNews.onReceive(this, it) }
    }

    override fun onStop() {
        unregisterReceiver(batteryNews)
        phone.windowClosed()
        // While live the notification keeps the link for the tiles and Mic Guard's buzz;
        // otherwise it closes with the window, as before
        if (!LinkService.holdsLink) phone.stop()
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

    /** Android 13 and newer ask before the live notification shows. Asked once, with the deck
     *  just open and nothing on air: at Go live its box covered the keys and Panic (hand
     *  test, 23 Dec). */
    private fun askForNotifications() {
        if (android.os.Build.VERSION.SDK_INT < 33 || deck.askedNotifications) return
        deck.askedNotifications = true
        val permission = android.Manifest.permission.POST_NOTIFICATIONS
        if (checkSelfPermission(permission) != android.content.pm.PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(permission), 7)
        }
    }

    /** Look › Buzz when I tap: a light tick on Panic, Undo and Mic at once; keys buzz on
     *  the PC's answer instead (plan 6.86), so the buzz means it worked. */
    private fun tapped() {
        if (phone.choices.options.buzz) tick()
    }

    /** Feel and sound (final design): Android's own key feedback, so each phone ticks as
     *  well as it can (and not at all if touch feedback is off in Android's settings), and
     *  its own click sound. */
    private fun touchFeel(tick: dev.projectcontrol.deck.ui.Tick, sound: Boolean) {
        val view = window.decorView
        when (tick) {
            dev.projectcontrol.deck.ui.Tick.Light -> view.performHapticFeedback(android.view.HapticFeedbackConstants.KEYBOARD_TAP)
            dev.projectcontrol.deck.ui.Tick.Strong -> view.performHapticFeedback(android.view.HapticFeedbackConstants.LONG_PRESS)
            dev.projectcontrol.deck.ui.Tick.Off -> Unit
        }
        if (sound) view.playSoundEffect(android.view.SoundEffectConstants.CLICK)
    }

    /** The phone's battery: percent (or null if Android won't say) and charging. */
    private var battery by androidx.compose.runtime.mutableStateOf<Pair<Int?, Boolean>>(null to false)
    private val batteryNews = object : android.content.BroadcastReceiver() {
        override fun onReceive(context: android.content.Context, intent: android.content.Intent) {
            val level = intent.getIntExtra(android.os.BatteryManager.EXTRA_LEVEL, -1)
            val scale = intent.getIntExtra(android.os.BatteryManager.EXTRA_SCALE, -1)
            val percent = if (level >= 0 && scale > 0) level * 100 / scale else null
            val plugged = intent.getIntExtra(android.os.BatteryManager.EXTRA_PLUGGED, 0) != 0
            battery = percent to plugged
        }
    }

    /** The last touch anywhere on the screen, for Dim when idle (a plain number: touches
     *  never redraw anything). */
    private var lastTouch = android.os.SystemClock.uptimeMillis()
    /** Dimmed now; a touch then only wakes the screen and never presses a key. */
    private var dimmed by androidx.compose.runtime.mutableStateOf(false)
    private var waking = false

    /** Look › Panic from both volume buttons (flow review item 43). */
    private val volumeChord = dev.projectcontrol.deck.ui.VolumeChord()

    /** Both volume buttons together run Panic, while the deck is on screen and the person
     *  turned it on. One button alone still changes the volume as usual. (onKeyDown and
     *  onKeyUp, not dispatchKeyEvent: AndroidX keeps that one to itself.) */
    private fun volumeUp(keyCode: Int): Boolean? = when (keyCode) {
        android.view.KeyEvent.KEYCODE_VOLUME_UP -> true
        android.view.KeyEvent.KEYCODE_VOLUME_DOWN -> false
        else -> null
    }

    private fun volumePanicOn(): Boolean = ::phone.isInitialized && phone.choices.options.volumePanic &&
        phone.screen == Screen.Live && phone.deckPart.deck != null &&
        !phone.livePart.panicOpen && !phone.livePart.askingPanic && !phone.livePart.checkOpen

    override fun onKeyDown(keyCode: Int, event: android.view.KeyEvent): Boolean {
        val up = volumeUp(keyCode) ?: return super.onKeyDown(keyCode, event)
        if (volumePanicOn() && event.repeatCount == 0 && volumeChord.pressed(up, event.eventTime)) {
            tapped()
            phone.livePart.panicTapped()
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    override fun onKeyUp(keyCode: Int, event: android.view.KeyEvent): Boolean {
        volumeUp(keyCode)?.let { volumeChord.released(it) }
        return super.onKeyUp(keyCode, event)
    }

    override fun dispatchTouchEvent(event: android.view.MotionEvent): Boolean {
        lastTouch = android.os.SystemClock.uptimeMillis()
        if (event.actionMasked == android.view.MotionEvent.ACTION_DOWN && dimmed) {
            dimmed = false
            waking = true
        }
        if (waking) {
            val over = event.actionMasked == android.view.MotionEvent.ACTION_UP || event.actionMasked == android.view.MotionEvent.ACTION_CANCEL
            if (over) waking = false
            return true
        }
        return super.dispatchTouchEvent(event)
    }

    /** Upright only, the phone's bars, and dimming: each follows Look at once. */
    @androidx.compose.runtime.Composable
    private fun ThisPhone(options: dev.projectcontrol.deck.ui.PhoneOptions, connected: Boolean, live: Boolean) {
        androidx.compose.runtime.LaunchedEffect(options.upright) {
            requestedOrientation = if (options.upright) {
                android.content.pm.ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
            } else {
                android.content.pm.ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            }
        }
        // Full screen while the deck is open (plan 5.4); pairing and setup keep the bars
        val fullScreen = options.hideBars && connected
        androidx.compose.runtime.LaunchedEffect(fullScreen) {
            val bars = androidx.core.view.WindowCompat.getInsetsController(window, window.decorView)
            if (fullScreen) {
                bars.systemBarsBehavior = androidx.core.view.WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                bars.hide(androidx.core.view.WindowInsetsCompat.Type.systemBars())
            } else {
                bars.show(androidx.core.view.WindowInsetsCompat.Type.systemBars())
            }
        }
        // Dim on the deck only: a tally light or desk sign is there to be seen, and a warning
        // from Mic Guard is never dimmed
        val onTheDeck = connected && phone.choices.tallyScene == null && phone.choices.deskSign == null
        val warning = phone.deckPart.alerts.isNotEmpty() || phone.livePart.askingPanic || phone.livePart.panicOpen || phone.livePart.checkOpen
        // Waits out the minute, looks again after any touch, and starts over after a wake
        androidx.compose.runtime.LaunchedEffect(options.dim, onTheDeck, warning, dimmed) {
            if (dimmed && !dev.projectcontrol.deck.ui.dimNow(options.dim, Long.MAX_VALUE, onTheDeck, warning)) dimmed = false
            while (!dimmed && options.dim) {
                val idle = android.os.SystemClock.uptimeMillis() - lastTouch
                if (dev.projectcontrol.deck.ui.dimNow(options.dim, idle, onTheDeck, warning)) {
                    dimmed = true
                } else {
                    kotlinx.coroutines.delay((dev.projectcontrol.deck.ui.DIM_AFTER_MS - idle).coerceAtLeast(1000))
                }
            }
        }
        androidx.compose.runtime.LaunchedEffect(dimmed) {
            window.attributes = window.attributes.apply {
                screenBrightness = if (dimmed) 0.05f else android.view.WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE
            }
        }
    }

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

    private fun scan() {
        scanner.launch(
            // The app's own frame and words over the camera (ScanActivity)
            ScanOptions()
                .setCaptureActivity(ScanActivity::class.java)
                .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
                .setBeepEnabled(false)
                .setOrientationLocked(false),
        )
    }

    @androidx.compose.runtime.Composable
    private fun PhoneApp() {
        // Look › Text size scales every word on top of the phone's own font size
        val density = androidx.compose.ui.platform.LocalDensity.current
        val scaled = androidx.compose.ui.unit.Density(density.density, density.fontScale * phone.choices.textSize / 100f)
        // Light or dark (plan 4.20): System follows the phone's own dark theme. The bars'
        // icons turn dark on Light so the clock and battery stay readable
        // The look (final design): the PC's, or one picked on this phone; following the PC,
        // Light or dark still picks between a dark look and Daylight
        val wantsDay = dev.projectcontrol.deck.ui.dayNow(phone.choices.options.theme, dev.projectcontrol.deck.ui.phoneIsDark())
        val chosenLook = phone.choices.options.look
        androidx.compose.runtime.SideEffect { dev.projectcontrol.deck.ui.Midnight.useLook(chosenLook, wantsDay) }
        val day = dev.projectcontrol.deck.ui.Midnight.day
        // The bars' style itself follows the look: Android puts that style back each time the
        // phone turns, so setting only the icons left them white on Light after a turn
        val turned = androidx.compose.ui.platform.LocalConfiguration.current.orientation
        androidx.compose.runtime.LaunchedEffect(day, turned) {
            val style = if (day) SystemBarStyle.light(Color.TRANSPARENT, BARS_ON_OLD_ANDROID) else SystemBarStyle.dark(Color.TRANSPARENT)
            enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            window.decorView.setBackgroundColor(if (day) 0xFFF2F2F7.toInt() else 0xFF0A0912.toInt())
        }
        val low = dev.projectcontrol.deck.ui.lowBattery(battery.first, battery.second)
        val moving = dev.projectcontrol.deck.ui.effectsOn(phone.choices.effects, weakPhone(), reducedMotion(), low)
        androidx.compose.runtime.CompositionLocalProvider(
            dev.projectcontrol.deck.ui.LocalLanguage provides phone.choices.language,
            androidx.compose.ui.platform.LocalDensity provides scaled,
            dev.projectcontrol.deck.ui.LocalEffects provides moving,
            dev.projectcontrol.deck.ui.LocalLowBattery provides low,
            dev.projectcontrol.deck.ui.LocalAbout provides dev.projectcontrol.deck.ui.AboutApp(BuildConfig.APP_NAME, BuildConfig.VERSION_NAME, BuildConfig.PUBLISHER, updated.value, ::openWhatsNew, ::updateSeen, ::shareLog, ::shareReport),
            dev.projectcontrol.deck.ui.LocalGuardNow provides dev.projectcontrol.deck.ui.GuardNow(phone.deckPart.guardApp, phone.deckPart.voiceDb, phone.deckPart::quietOnPurpose),
            dev.projectcontrol.deck.ui.LocalChatTrouble provides dev.projectcontrol.deck.chat.troubleLines(phone.chatPart.chatTrouble),
            dev.projectcontrol.deck.ui.LocalModeStay provides phone::stayInMode,
            dev.projectcontrol.deck.ui.LocalFeel provides dev.projectcontrol.deck.ui.Feel(
                phone.choices.options.tick,
                dev.projectcontrol.deck.ui.keySoundNow(phone.choices.options.keySounds, phone.deckPart.state),
                phone.choices.options.keysMove,
                ::touchFeel,
            ),
            dev.projectcontrol.deck.ui.LocalBarLevels provides dev.projectcontrol.deck.ui.BarLevels(phone.deckPart::volume, phone.deckPart::mute),
            dev.projectcontrol.deck.ui.LocalTimerPick provides phone::startTimer,
            dev.projectcontrol.deck.ui.LocalClockReminders provides dev.projectcontrol.deck.ui.ClockReminders(
                phone.showPart.clockReminders, phone.showPart::addClockReminder, phone.showPart::removeClockReminder,
            ),
            dev.projectcontrol.deck.ui.LocalTalkTools provides dev.projectcontrol.deck.ui.TalkTools(phone::present, phone::talkBuzz),
            dev.projectcontrol.deck.ui.LocalCallTools provides dev.projectcontrol.deck.ui.CallTools(callNotes, phone::callBoth, ::copyText),
            androidx.compose.ui.platform.LocalViewConfiguration provides dev.projectcontrol.deck.ui.HoldConfiguration(
                androidx.compose.ui.platform.LocalViewConfiguration.current,
                phone.choices.options.hold.ms,
            ),
        ) {
            Screens()
        }
    }

    @androidx.compose.runtime.Composable
    private fun Screens() {
        val name = BuildConfig.APP_NAME
        val deck = phone.deckPart.deck
        val app: @androidx.compose.runtime.Composable (String) -> String = { words -> t(words).replace("{app}", name) }
        val pc: @androidx.compose.runtime.Composable (String, String) -> String = { words, pcName ->
            t(words).replace("{pc}", pcName.ifBlank { t("your PC") })
        }
        // Identify: the PC asked which phone this is; its name, big, for 3 s
        val identifying = phone.choices.identifying
        if (identifying != null) {
            dev.projectcontrol.deck.ui.IdentifyScreen(identifying, phone.choices::identified)
            return
        }
        // A tally phone keeps its place by the camera: no link says NO LINK, never Off air
        val tally = phone.choices.tallyScene
        if (tally != null && (phone.screen is Screen.Reaching || phone.screen is Screen.Problem)) {
            TallyScreen(tally, tallyState(tally, null, linked = false)) { phone.choices.chooseTally(null) }
            return
        }
        // Look › Keep the screen on: while connected (like a real control deck), only while
        // live, or as the phone says. The phone's own timeout comes back the moment it isn't.
        val options = phone.choices.options
        val connected = phone.screen == Screen.Live
        val live = phone.deckPart.state?.let { dev.projectcontrol.deck.ui.onAir(it, false) || dev.projectcontrol.deck.ui.onAir(it, true) } == true
        val awake = dev.projectcontrol.deck.ui.keepAwake(options.screenOn, connected, live)
        androidx.compose.runtime.DisposableEffect(awake) {
            val flag = android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
            if (awake) window.addFlags(flag) else window.clearFlags(flag)
            onDispose { window.clearFlags(flag) }
        }
        ThisPhone(options, connected, live)
        // Live: the notification starts, from the window while it's on screen (module 53)
        val background = dev.projectcontrol.deck.ui.startsBackgroundLink(connected, phone.deckPart.state)
        androidx.compose.runtime.LaunchedEffect(background) { if (background) LinkService.start(this@MainActivity) }
        val calm = dev.projectcontrol.deck.ui.calmToAsk(connected && phone.deckPart.deck != null, phone.deckPart.state, phone.choices.tourStep != null) &&
            !phone.livePart.checkOpen && !phone.livePart.askingPanic && !phone.livePart.panicOpen
        androidx.compose.runtime.LaunchedEffect(calm) { if (calm) askForNotifications() }
        val forgetAsked = androidx.compose.runtime.saveable.rememberSaveable { androidx.compose.runtime.mutableStateOf(false) }
        val handStep = androidx.compose.runtime.saveable.rememberSaveable { androidx.compose.runtime.mutableStateOf(false) }
        // The deck, live, or (`reaching`: those words) as it was while the phone reaches the PC
        val theDeck: @androidx.compose.runtime.Composable (dev.projectcontrol.deck.model.Deck, String?) -> Unit = { shown, reaching ->
            DeckScreen(
                shown, phone.deckPart.state.takeIf { reaching == null }, place = place,
                onPress = { phone.deckPart.press(it) }, onSlot = { key, slot -> phone.deckPart.press(key, slot) },
                onPanic = { tapped(); phone.livePart.panicTapped() }, onUndo = { tapped(); phone.deckPart.undo() }, toast = reaching ?: phone.deckPart.toast, toastHoldable = phone.deckPart.toast != null && phone.deckPart.toast == phone.deckPart.holdableToast,
                alerts = phone.deckPart.alerts, onMeantIt = phone.deckPart::meantIt,
                onGuardUnmute = phone.deckPart::guardUnmute, onGuardPause = phone.deckPart::guardPause, onMicSettings = phone.deckPart::micSettings, onGuardResume = phone.deckPart::guardResume,
                clockAt = ::clockAt,
                onUseDeck = phone.deckPart::useDeck, onVolume = phone.deckPart::volume, onStep = phone.deckPart::step, onMute = phone.deckPart::mute,
                keySize = phone.choices.keySize, onKeySize = phone.choices::chooseKeySize,
                pageLayout = phone.choices.pageLayouts[shown.id] ?: dev.projectcontrol.deck.ui.PageLayout(),
                onPageLayout = { layout -> phone.choices.choosePageLayout(shown.id, layout) },
                textSize = phone.choices.textSize, onTextSize = phone.choices::chooseTextSize,
                panicLeft = phone.choices.panicLeft, onPanicLeft = phone.choices::choosePanicLeft,
                effects = phone.choices.effects, onEffects = phone.choices::chooseEffects,
                sounds = phone.soundsPart.sounds, onSound = phone.soundsPart::playSound, onStopSound = phone.soundsPart::stopSound, onSoundTest = phone.soundsPart::soundTest,
                tallyScene = phone.choices.tallyScene, onTallyScene = phone.choices::chooseTally,
                jobScreen = phone.choices.jobScreen, onJobScreen = phone.choices::chooseJobScreen,
                deskSign = phone.choices.deskSign, onDeskSign = phone.choices::chooseDeskSign, onPutUpSign = phone.showPart::putUpSign,
                jobChat = phone.choices.jobChat, onJobChatTaken = phone.choices::jobChatTaken,
                panicHidden = phone.livePart.stillHidden, onPanicHidden = phone.livePart::reopenPanic,
                chat = phone.chatPart.chat,
                chatPinned = phone.chatPart.chatPinned, chatHidden = phone.chatPart.chatHidden,
                onChatPin = phone.chatPart::pinChat, onChatMark = phone.chatPart::markFromChat, onGiveawayDraw = phone::giveawayDraw, onChatHide = phone.chatPart::hideChat, onChatUndoHide = phone.chatPart::undoHideChat,
                previewOpen = phone.previewPart.previewOpen, onPreview = phone.previewPart::openPreview,
                programPicture = phone.previewPart.programPicture, previewPicture = phone.previewPart.previewPicture,
                onPreviewFirst = phone.previewPart::previewFirst, onPutInPreview = phone.previewPart::putInPreview, onAir = phone.previewPart::putOnAir, onTransition = phone.previewPart::chooseTransition, keyWords = phone.deckPart.keyWords,
                numbers = phone.previewPart.numbers, onWantNumbers = phone.previewPart::wantNumbers,
                tourStep = phone.choices.tourStep.takeIf { reaching == null }, onTourNext = phone.choices::tourNext, onTourSkip = phone.choices::tourSkip,
                plan = phone.showPart.plan, planRun = phone.showPart.planRun, clock = phone.showPart.clock, reminder = phone.showPart.reminder,
                onPlan = phone.showPart::changePlan, onStartPlan = phone.showPart::startPlan, onNextPart = phone.showPart::nextPart,
                onStopPlan = phone.showPart::stopPlan, onReminder = phone.showPart::chooseReminder,
                breakFrom = phone.showPart.breakFrom, onBreak = phone.showPart::planBreak, onBack = phone.showPart::planBack,
                focus = phone.showPart.focus, focusAsk = phone.showPart.focusAsk, onFocus = phone.showPart::startFocus,
                onFocusBreak = phone.showPart::takeBreak, onFocusStop = phone.showPart::stopFocus,
                signFollows = phone.showPart.signFollows, onSignFollows = phone.showPart::chooseSignFollows,
                onTick = ::tick,
                language = phone.choices.language, onLanguage = phone.choices::chooseLanguage, onMic = { tapped(); phone.deckPart.mic() },
                options = phone.choices.options, onOptions = phone.choices::chooseOptions,
                phoneName = phone.choices.phoneLabel, onRename = phone.choices::rename, onUnpair = phone::unpair,
                battery = dev.projectcontrol.deck.ui.batteryWords(battery.first, battery.second, live),
            )
        }
        when (val screen = phone.screen) {
            Screen.Unpaired -> if (!phone.choices.welcomed && handStep.value) {
                // Your hand (final design): before pairing; Skip leaves right hand, medium keys
                val choices = phone.choices
                dev.projectcontrol.deck.ui.HandScreen(
                    choices.panicLeft, choices::choosePanicLeft, choices.keySize, choices::chooseKeySize,
                    choices.options.buzz, { choices.chooseOptions(choices.options.copy(buzz = it)) },
                    choices.options.screenOn, { choices.chooseOptions(choices.options.copy(screenOn = it)) },
                    onContinue = { phone.welcome() },
                    onSkip = {
                        choices.choosePanicLeft(dev.projectcontrol.deck.ui.HAND_SKIPPED.first)
                        choices.chooseKeySize(dev.projectcontrol.deck.ui.HAND_SKIPPED.second)
                        phone.welcome()
                    },
                )
            } else if (!phone.choices.welcomed) {
                dev.projectcontrol.deck.ui.WelcomeScreen(name, onStart = { handStep.value = true }, onSample = phone::skipPairing)
            } else PairScreen(
                name, "Pair with your PC",
                app("On your PC, open {app}, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi."),
                "Scan the QR code", ::scan,
                "Pair without the camera", phone::lookForPcs,
                "Skip for now", phone::skipPairing,
                link = "No Wi-Fi? Use a USB cable: turn on USB tethering", onLink = ::openTethering,
                step = if (handStep.value) "Step 3 of 3: pair with your PC" else null,
            )
            Screen.Sample -> {
                // Back goes where they came from; pairing goes on to the step after the welcome
                dev.projectcontrol.deck.ui.CloseOnBack(true, phone::backToPairing)
                SampleScreen(name) { handStep.value = true; phone.backToPairing() }
            }
            Screen.Looking -> PairScreen(
                name, "Looking for your PC…", app("On the same Wi-Fi, with {app} open."),
                null, {}, "Cancel", phone::backToPairing, busy = true,
            )
            is Screen.Choosing -> if (screen.pcs.isEmpty()) {
                PairScreen(
                    name, "No PC found",
                    app("Check the PC is on, {app} is open, and both are on the same Wi-Fi. Some routers hide devices from each other: then scan the QR code."),
                    "Look again", phone::lookForPcs, "Scan the QR code", ::scan,
                    link = "No Wi-Fi? Use a USB cable: turn on USB tethering", onLink = ::openTethering,
                )
            } else {
                ChoiceScreen(name, "Which PC is yours?", screen.pcs.map { it.name }) { index -> phone.pairWith(screen.pcs[index]) }
            }
            is Screen.Code -> PairScreen(
                name, screen.digits.chunked(3).joinToString(" "),
                pc("Check {pc} shows the same number, then press Yes on the PC. If the numbers differ, press No there: someone else may be asking.", screen.pcName),
                null, {}, "Cancel", phone::pairAgain,
            )
            // The deck as it was, at once: a page of its own for a second at every start read as slow
            is Screen.Reaching -> if (screen.known && deck != null) pc("Reaching {pc}…", screen.pcName).let { words ->
                dev.projectcontrol.deck.ui.ReachingDeck(words) { theDeck(deck, words) }
            } else PairScreen(name, pc("Reaching {pc}…", screen.pcName), "This takes a moment.", null, {})
            // Pair again forgets this PC, so it asks first: a dropped link usually comes back
            is Screen.Problem -> if (forgetAsked.value) PairScreen(
                name, "Forget this PC?",
                pc("You'll need to scan the QR code on {pc} again. Your deck stays on the PC.", ""),
                "Keep it", { forgetAsked.value = false },
                "Forget and pair again", { forgetAsked.value = false; phone.pairAgain() }, icon = "studio",
            ) else if (screen.canRetry && deck != null) {
                // A link that dropped with a deck on screen: the deck stays, dimmed, with a banner
                dev.projectcontrol.deck.ui.LostPc(deck, screen.words, phone::start, { forgetAsked.value = true }, screen.trying)
            } else if (screen.stranger) PairScreen(
                // The PC answers, so nothing to check: pairing is the one way on
                name, "Pair with your PC again", screen.words,
                "Scan the QR code", ::scan, "Pair without the camera", phone::lookForPcs, icon = "studio",
            ) else PairScreen(
                name, if (screen.canRetry) "Reconnecting…" else "Not connected",
                if (screen.canRetry) screen.words + "\n\n" + t("Trying again by itself. You don't have to do anything.") else screen.words,
                if (screen.canRetry) "Try again" else "Scan the QR code", if (screen.canRetry) phone::start else ::scan,
                if (screen.paired) "Pair again" else "Pair without the camera", if (screen.paired) ({ forgetAsked.value = true }) else phone::lookForPcs, icon = "studio",
                // Plan 5.22: what to check, and the cable, while it can't reach the PC
                link = if (screen.answered) null else dev.projectcontrol.deck.ui.CABLE_LINK, onLink = ::openTethering,
                checks = if (screen.answered) emptyList() else dev.projectcontrol.deck.ui.NOT_CONNECTED_CHECKS,
            )
            Screen.Live -> if (phone.livePart.checkOpen) {
                CheckScreen(
                    name, phone.livePart.check.map { CheckItem(it.id, it.words, it.fix, it.fixWords) }, phone.livePart.passed,
                    phone.livePart.goLive, phone.livePart.countdown, phone.livePart::chooseCountdown,
                    { index -> phone.livePart.check.getOrNull(index)?.fix?.let(phone.deckPart::fix) }, phone.deckPart::fixSafe,
                    phone.livePart::goLiveAnyway, phone.livePart::cancelCountdown, phone.livePart::closeCheck,
                    micTest = phone.livePart.micTest, onTestMic = phone.livePart::testMic,
                )
            } else if (phone.livePart.askingPanic) {
                PanicAsk({ phone.livePart.panic() }, phone.livePart::cancelPanic) { part -> phone.livePart.panic(part) }
            } else if (phone.livePart.panicOpen) {
                PanicSheet(phone.livePart.panicItems, phone.livePart::bringBack, phone.livePart::panicAgain, phone.livePart::undoAll, phone.livePart::closePanic, phone.deckPart.state?.let { dev.projectcontrol.deck.ui.onAir(it, false) || dev.projectcontrol.deck.ui.onAir(it, true) } == true, phone.livePart::endStream, phone.livePart.panicUnreached, phone.livePart::panicResend)
            } else if (deck == null) {
                PairScreen(name, "Connected", "Waiting for your deck…", null, {})
            } else {
                theDeck(deck, null)
            }
        }
    }
}

/** Behind the bars on Light where Android can't draw their icons dark (Android 7 and older). */
private const val BARS_ON_OLD_ANDROID = 0x801B1B1B.toInt()

/** "21:40", or "9:40 PM", on this phone's clock for the PC's seconds since 1970, or null once passed. */
private fun clockAt(seconds: Long): String? {
    val millis = seconds * 1000
    if (millis <= System.currentTimeMillis()) return null
    val at = java.util.Calendar.getInstance().apply { timeInMillis = millis }
    return dev.projectcontrol.deck.ui.clockWords(at.get(java.util.Calendar.HOUR_OF_DAY) * 60 + at.get(java.util.Calendar.MINUTE))
}
