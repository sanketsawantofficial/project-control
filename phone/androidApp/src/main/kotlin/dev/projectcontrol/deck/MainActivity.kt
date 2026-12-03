package dev.projectcontrol.deck

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import dev.projectcontrol.deck.ui.CheckScreen
import dev.projectcontrol.deck.ui.ChoiceScreen
import dev.projectcontrol.deck.ui.DeckScreen
import dev.projectcontrol.deck.ui.PairScreen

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
                .setPrompt("Scan the QR code on your PC: Phones, Add a phone")
                .setBeepEnabled(false)
                .setOrientationLocked(false),
        )
    }

    @androidx.compose.runtime.Composable
    private fun PhoneApp() {
        val name = BuildConfig.APP_NAME
        val deck = phone.deck
        when (val screen = phone.screen) {
            Screen.Unpaired -> PairScreen(
                name, "Pair with your PC",
                "On your PC, open $name, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi.",
                "Scan the QR code", ::scan,
                "Pair without the camera", phone::lookForPcs,
            )
            Screen.Looking -> PairScreen(name, "Looking for your PC…", "On the same Wi-Fi, with $name open.", null, {})
            is Screen.Choosing -> if (screen.pcs.isEmpty()) {
                PairScreen(
                    name, "No PC found",
                    "Check the PC is on, $name is open, and both are on the same Wi-Fi. Some routers hide devices from each other: then scan the QR code.",
                    "Look again", phone::lookForPcs, "Scan the QR code", ::scan,
                )
            } else {
                ChoiceScreen(name, "Which PC is yours?", screen.pcs.map { it.name }) { index -> phone.pairWith(screen.pcs[index]) }
            }
            is Screen.Code -> PairScreen(
                name, screen.digits.chunked(3).joinToString(" "),
                "Check ${screen.pcName.ifBlank { "your PC" }} shows the same number, then press Yes on the PC. If the numbers differ, press No there: someone else may be asking.",
                null, {}, "Cancel", phone::pairAgain,
            )
            is Screen.Reaching -> PairScreen(name, "Reaching ${screen.pcName.ifBlank { "your PC" }}…", "This takes a moment.", null, {})
            is Screen.Problem -> PairScreen(
                name, "Not connected", screen.words,
                if (screen.canRetry) "Try again" else "Scan the QR code", if (screen.canRetry) phone::start else ::scan,
                "Pair again", phone::pairAgain,
            )
            Screen.Live -> if (phone.check.isNotEmpty()) {
                CheckScreen(
                    name, phone.check.map { it.words to it.fixWords }, { index -> phone.check[index].fix?.let(phone::fix) },
                    phone::goLiveAnyway, phone::closeCheck,
                )
            } else if (deck == null) {
                PairScreen(name, "Connected", "Waiting for your deck…", null, {})
            } else {
                DeckScreen(
                    deck, phone.state, onPress = phone::press, onPanic = phone::panic, onUndo = phone::undo, toast = phone.toast,
                    alerts = phone.alerts, onMeantIt = phone::meantIt,
                    onUseDeck = phone::useDeck, onVolume = phone::volume, onMute = phone::mute,
                    keySize = phone.keySize, onKeySize = phone::chooseKeySize,
                    sounds = phone.sounds, onSound = phone::playSound, onStopSound = phone::stopSound,
                    tallyScene = phone.tallyScene, onTallyScene = phone::chooseTally,
                    chat = phone.chat,
                )
            }
        }
    }
}
