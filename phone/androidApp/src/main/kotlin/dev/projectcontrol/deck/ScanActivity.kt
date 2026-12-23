package dev.projectcontrol.deck

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.View
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.viewinterop.AndroidView
import com.journeyapps.barcodescanner.CaptureManager
import com.journeyapps.barcodescanner.DecoratedBarcodeView
import com.journeyapps.barcodescanner.Size
import dev.projectcontrol.deck.ui.CameraOffScreen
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

    /** Android said no to the camera: how to allow it, in place of the camera. */
    private var refused by mutableStateOf(false)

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
            CompositionLocalProvider(
                LocalLanguage provides choices.language,
                LocalDensity provides Density(density.density, density.fontScale * choices.textSize / 100f),
            ) {
                if (refused) CameraOffScreen(BuildConfig.APP_NAME, onAllow = ::allowCamera, onWithout = ::withoutCamera, onCancel = ::finish)
                else ScanScreen(onCancel = ::finish) { AndroidView({ camera }) }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        // Allowed in Android's settings meanwhile: the camera opens
        if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) refused = false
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
        // A no stays here: the library's own box said to restart the phone (hand test, 23 Dec)
        val camera = permissions.indexOf(Manifest.permission.CAMERA)
        if (camera >= 0 && grantResults.getOrNull(camera) != PackageManager.PERMISSION_GRANTED) {
            refused = true
        } else {
            refused = false
            reader.onRequestPermissionsResult(requestCode, permissions, grantResults)
        }
    }

    /** Android's box once more while it still shows one; after that only its settings can. */
    private fun allowCamera() {
        if (shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)) {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), CaptureManager.getCameraPermissionReqCode())
            return
        }
        val page = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null))
        runCatching { startActivity(page) }
    }

    private fun withoutCamera() {
        setResult(RESULT_CANCELED, Intent().putExtra(WITHOUT_CAMERA, true))
        finish()
    }

    companion object {
        /** The scanner closed so the phone can pair by numbers instead. */
        const val WITHOUT_CAMERA = "without_camera"
    }
}
