// The watch app: what the phone sends goes to the screen (WatchScreen, in shared), and what
// is tapped there goes to the phone.
package dev.projectcontrol.deck.wear

import android.os.Bundle
import android.os.VibrationEffect
import android.os.Vibrator
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.google.android.gms.wearable.MessageClient
import com.google.android.gms.wearable.Wearable
import dev.projectcontrol.deck.ui.WatchScreen
import dev.projectcontrol.deck.watch.WATCH_DECK
import dev.projectcontrol.deck.watch.WATCH_HELLO
import dev.projectcontrol.deck.watch.WATCH_HELLO_EVERY_MS
import dev.projectcontrol.deck.watch.WATCH_WAITS_MS
import dev.projectcontrol.deck.watch.WatchDeck
import dev.projectcontrol.deck.watch.readWatchDeck

class WatchActivity : ComponentActivity() {
    private var shown by mutableStateOf(WatchDeck.Waiting)

    /** No phone answered yet: true once a message went to no phone at all. */
    private var noPhone by mutableStateOf(false)

    private val heard = MessageClient.OnMessageReceivedListener { event ->
        if (event.path == WATCH_DECK) {
            shown = readWatchDeck(event.data)
            noPhone = false
        }
    }

    private val clock = android.os.Handler(android.os.Looper.getMainLooper())
    private val hello = object : Runnable {
        override fun run() {
            send(WATCH_HELLO)
            clock.postDelayed(this, WATCH_HELLO_EVERY_MS)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { WatchScreen(shown, noPhone, ::send) }
    }

    override fun onResume() {
        super.onResume()
        Wearable.getMessageClient(this).addListener(heard)
        clock.post(hello)
        clock.postDelayed({ if (shown === WatchDeck.Waiting) shown = WatchDeck.Waiting.copy(trying = false) }, WATCH_WAITS_MS)
    }

    override fun onPause() {
        clock.removeCallbacksAndMessages(null)
        Wearable.getMessageClient(this).removeListener(heard)
        super.onPause()
    }

    /** Ask the phone. A watch with no phone in reach says so instead of guessing. */
    private fun send(path: String, data: ByteArray = ByteArray(0)) {
        Wearable.getNodeClient(this).connectedNodes
            .addOnSuccessListener { nodes ->
                noPhone = nodes.isEmpty()
                for (node in nodes) Wearable.getMessageClient(this).sendMessage(node.id, path, data)
            }
            .addOnFailureListener { noPhone = true }
        if (path != WATCH_HELLO) buzz()
    }

    private fun buzz() {
        val vibrator = getSystemService(Vibrator::class.java) ?: return
        vibrator.vibrate(VibrationEffect.createOneShot(30, VibrationEffect.DEFAULT_AMPLITUDE))
    }
}
