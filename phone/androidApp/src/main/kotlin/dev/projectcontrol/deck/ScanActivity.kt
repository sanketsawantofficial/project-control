package dev.projectcontrol.deck

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.viewinterop.AndroidView
import com.journeyapps.barcodescanner.CaptureManager
import com.journeyapps.barcodescanner.DecoratedBarcodeView
import com.journeyapps.barcodescanner.Size
import dev.projectcontrol.deck.ui.LocalLanguage
import dev.projectcontrol.deck.ui.ScanScreen
import dev.projectcontrol.deck.ui.scanFrame

/**
 * The QR scanner (design audit, 22 December): the library's camera and reader under the
 * app's own frame and words, instead of the library's page. It turns with the phone, and
 * is made again for each turn so the camera's picture stays upright.
 */
class ScanActivity : ComponentActivity() {
    private lateinit var reader: CaptureManager

    override fun onCreate(savedInstanceState: Bundle?) {
        // Light icons: the camera's picture is behind the clock and battery
        val bars = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        super.onCreate(savedInstanceState)
        val camera = DecoratedBarcodeView(this)
        camera.viewFinder.visibility = View.GONE
        camera.statusView.visibility = View.GONE
        // The camera reads the square the frame shows
        val screen = resources.displayMetrics
        val frame = (scanFrame((minOf(screen.widthPixels, screen.heightPixels) / screen.density).toInt()) * screen.density).toInt()
        camera.barcodeView.framingRectSize = Size(frame, frame)
        // Asks for the camera, reads the code, and gives it back to MainActivity
        reader = CaptureManager(this, camera)
        reader.initializeFromIntent(intent, savedInstanceState)
        reader.decode()
        val choices = deck.phone.choices
        setContent {
            val density = LocalDensity.current
            AndroidView({ camera }, Modifier.fillMaxSize())
            CompositionLocalProvider(
                LocalLanguage provides choices.language,
                LocalDensity provides Density(density.density, density.fontScale * choices.textSize / 100f),
            ) { ScanScreen(onCancel = ::finish) }
        }
    }

    override fun onResume() {
        super.onResume()
        reader.onResume()
    }

    override fun onPause() {
        super.onPause()
        reader.onPause()
    }

    override fun onDestroy() {
        super.onDestroy()
        reader.onDestroy()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        reader.onSaveInstanceState(outState)
    }

    @Suppress("OVERRIDE_DEPRECATION", "DEPRECATION")
    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        reader.onRequestPermissionsResult(requestCode, permissions, grantResults)
    }
}
