package dev.projectcontrol.deck

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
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
        phone = PhoneController(PairingStore(this), PcFinder(this))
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
            )
            is Screen.Reaching -> PairScreen(name, "Reaching ${screen.pcName.ifBlank { "your PC" }}…", "This takes a moment.", null, {})
            is Screen.Problem -> PairScreen(
                name, "Not connected", screen.words,
                if (screen.canRetry) "Try again" else "Scan the QR code", if (screen.canRetry) phone::start else ::scan,
                "Pair again", phone::pairAgain,
            )
            Screen.Live -> if (deck == null) {
                PairScreen(name, "Connected", "Waiting for your deck…", null, {})
            } else {
                DeckScreen(deck, phone.state, onPress = phone::press, onPanic = phone::panic, onUndo = phone::undo, toast = phone.toast)
            }
        }
    }
}
