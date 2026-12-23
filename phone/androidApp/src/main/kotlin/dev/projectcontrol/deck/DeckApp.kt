// The one controller for the whole app: the window, the notification while live and the
// Quick Settings tiles all share one link to the PC (module 53).
package dev.projectcontrol.deck

import android.app.Application
import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch

class DeckApp : Application() {
    val phone: PhoneController by lazy { PhoneController(PairingStore(this), PcFinder(this), ::buzz, ::about, ::answerBuzz, ::routes) }

    /** What this phone says about itself to its own PC (module 67): battery, how it's
     *  connected, Android's and the app's versions, and whether it's a slow phone. Only to
     *  the paired PC, over the encrypted link; nothing else leaves the phone. */
    private fun about(): kotlinx.serialization.json.JsonObject {
        val battery = registerReceiver(null, android.content.IntentFilter(android.content.Intent.ACTION_BATTERY_CHANGED))
        val level = battery?.getIntExtra(android.os.BatteryManager.EXTRA_LEVEL, -1) ?: -1
        val scale = battery?.getIntExtra(android.os.BatteryManager.EXTRA_SCALE, -1) ?: -1
        val status = battery?.getIntExtra(android.os.BatteryManager.EXTRA_STATUS, -1) ?: -1
        val charging = status == android.os.BatteryManager.BATTERY_STATUS_CHARGING || status == android.os.BatteryManager.BATTERY_STATUS_FULL
        val net = getSystemService(android.net.ConnectivityManager::class.java)
        val caps = net?.activeNetwork?.let { net.getNetworkCapabilities(it) }
        val network = when {
            caps == null -> "other"
            caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_WIFI) -> "wifi"
            caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_ETHERNET) -> "cable"
            else -> "other"
        }
        val manager = getSystemService(ACTIVITY_SERVICE) as? android.app.ActivityManager
        val weak = manager != null && (manager.isLowRamDevice || manager.memoryClass <= 128)
        val reduced = android.provider.Settings.Global.getFloat(contentResolver, android.provider.Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        return kotlinx.serialization.json.buildJsonObject {
            if (level >= 0 && scale > 0) put("battery", kotlinx.serialization.json.JsonPrimitive(level * 100 / scale))
            put("charging", kotlinx.serialization.json.JsonPrimitive(charging))
            put("network", kotlinx.serialization.json.JsonPrimitive(network))
            put("android", kotlinx.serialization.json.JsonPrimitive(Build.VERSION.RELEASE))
            put("app", kotlinx.serialization.json.JsonPrimitive(BuildConfig.VERSION_NAME))
            put("weak", kotlinx.serialization.json.JsonPrimitive(weak))
            put("reduced", kotlinx.serialization.json.JsonPrimitive(reduced))
        }
    }

    /**
     * The networks to reach the PC by, first to last. Android sends everything over mobile
     * data while the Wi-Fi has no internet (a router that's offline, the PC's own hotspot),
     * and the PC isn't there: then the Wi-Fi goes first, by name. Otherwise Android's pick.
     */
    @Suppress("DEPRECATION")
    private fun routes(): List<javax.net.SocketFactory?> = runCatching {
        val net = getSystemService(android.net.ConnectivityManager::class.java)
        fun wifi(network: android.net.Network?) =
            net.getNetworkCapabilities(network)?.hasTransport(android.net.NetworkCapabilities.TRANSPORT_WIFI) == true
        if (wifi(net.activeNetwork)) listOf(null) else listOfNotNull(net.allNetworks.firstOrNull(::wifi)?.socketFactory) + null
    }.getOrDefault(listOf(null))

    /** Told by Android the moment a Wi-Fi is there again. */
    private fun followWifi() {
        val net = getSystemService(android.net.ConnectivityManager::class.java) ?: return
        val wifi = android.net.NetworkRequest.Builder().addTransportType(android.net.NetworkCapabilities.TRANSPORT_WIFI).build()
        val main = android.os.Handler(android.os.Looper.getMainLooper())
        runCatching {
            net.registerNetworkCallback(wifi, object : android.net.ConnectivityManager.NetworkCallback() {
                override fun onAvailable(network: android.net.Network) {
                    // A moment for the address to settle
                    main.postDelayed({ phone.networkBack() }, 300)
                }
            })
        }
    }

    override fun onCreate() {
        super.onCreate()
        followWifi()
        // The home screen widget follows what the PC confirms: redrawn only when its words
        // change, and at once when the app starts (a killed app leaves its last picture)
        Widgets.refreshAll(this)
        kotlinx.coroutines.MainScope().launch {
            androidx.compose.runtime.snapshotFlow {
                val state = phone.deckPart.state
                listOf(
                    dev.projectcontrol.deck.ui.widgetLook(phone.connected, state, phone.deckPart.alerts.values.firstOrNull(), phone.paired),
                    dev.projectcontrol.deck.ui.micWidgetLook(phone.connected, state, phone.paired),
                    dev.projectcontrol.deck.ui.healthLine(phone.connected, state, phone.deckPart.alerts),
                    dev.projectcontrol.deck.ui.widgetKeys(phone.deckPart.deck).map { it.id to it.label },
                    // When the stream started, not the time itself: the widget's clock counts by itself
                    state?.get("liveAnySince"),
                    phone.choices.language,
                )
            }.distinctUntilChanged().collect { Widgets.refreshAll(this@DeckApp) }
        }
        // A paired watch follows the same: sent only when what it shows changes
        kotlinx.coroutines.MainScope().launch {
            androidx.compose.runtime.snapshotFlow { WatchBridge.now(this@DeckApp).decodeToString() }
                .distinctUntilChanged()
                .collect { WatchBridge.send(this@DeckApp, it.encodeToByteArray()) }
        }
    }

    /** Asked for notifications once this run (Android 13 and newer). */
    var askedNotifications = false

    /** Mic Guard's buzz: the PC never makes a sound (CLAUDE.md). Works with the window closed. */
    @Suppress("DEPRECATION")
    /** The answer to a key (plan 6.86): one short tick when it worked, two when it failed. */
    private fun answerBuzz(worked: Boolean) {
        val vibrator = getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator ?: return
        val pattern = if (worked) longArrayOf(0, 12) else longArrayOf(0, 40, 80, 40)
        if (Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(VibrationEffect.createWaveform(pattern, -1))
        } else {
            vibrator.vibrate(pattern, -1)
        }
    }

    private fun buzz() {
        val vibrator = getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator ?: return
        if (Build.VERSION.SDK_INT >= 26) {
            vibrator.vibrate(VibrationEffect.createWaveform(longArrayOf(0, 300, 150, 300), -1))
        } else {
            vibrator.vibrate(longArrayOf(0, 300, 150, 300), -1)
        }
    }
}

/** The app's one controller, from any part of it. */
val Context.deck: DeckApp get() = applicationContext as DeckApp
