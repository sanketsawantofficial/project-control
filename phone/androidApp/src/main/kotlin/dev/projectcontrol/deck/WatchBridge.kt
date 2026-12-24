// The watch deck's phone end (owner's pick, 16 Dec): the watch asks, the phone runs it as
// its own tap and tells the watch what to show. Only through Google's Wear OS data layer,
// which carries messages only between this app and its own watch app (same id, same
// signing key) on a watch paired with this phone. Nothing goes to the internet.
//
// A phone without Google Play services has no watch link: every call fails quietly and
// the rest of the app is untouched.
package dev.projectcontrol.deck

import android.content.Context
import android.os.Handler
import android.os.Looper
import com.google.android.gms.wearable.MessageEvent
import com.google.android.gms.wearable.Wearable
import com.google.android.gms.wearable.WearableListenerService
import dev.projectcontrol.deck.watch.WATCH_DECK
import dev.projectcontrol.deck.watch.WATCH_HELLO
import dev.projectcontrol.deck.watch.WATCH_LEVEL
import dev.projectcontrol.deck.watch.WATCH_MIC
import dev.projectcontrol.deck.watch.WATCH_PANIC
import dev.projectcontrol.deck.watch.WATCH_PRESS
import dev.projectcontrol.deck.watch.watchDeck
import dev.projectcontrol.deck.watch.watchKey
import dev.projectcontrol.deck.watch.watchLevel

object WatchBridge {
    /** What the watch should show now, as the phone sees it. */
    fun now(context: Context): ByteArray {
        val phone = context.deck.phone
        val part = phone.deckPart
        return watchDeck(phone.connected, part.deck, part.state, part.alerts, part.toast, phone.choices.language, phone.paired, phone.reaching)
            .toString().encodeToByteArray()
    }

    /** Send what to show to every watch paired with this phone; none paired, nothing sent. */
    fun send(context: Context, what: ByteArray = now(context)) {
        val app = context.applicationContext
        runCatching {
            Wearable.getNodeClient(app).connectedNodes.addOnSuccessListener { nodes ->
                for (node in nodes) {
                    runCatching { Wearable.getMessageClient(app).sendMessage(node.id, WATCH_DECK, what) }
                }
            }
        }
    }

    /** A message from the watch, on the main thread, as the phone's own tap. */
    fun heard(context: Context, path: String, data: ByteArray) {
        val phone = context.deck.phone
        // With the phone's app closed its link is closed too: each message reaches the PC
        // first, so Panic held on the watch never goes nowhere
        phone.reach({ send(context) }) {
            done(phone, path, data)
            send(context)
        }
        send(context) // "Reaching your PC…" meanwhile
    }

    private fun done(phone: PhoneController, path: String, data: ByteArray) {
        when (path) {
            // Only a key the watch shows now; an old id after a deck change does nothing
            WATCH_PRESS -> watchKey(phone.deckPart.deck, data.decodeToString())?.let { phone.deckPart.press(it) }
            // Held on the watch on purpose: no second question on the phone
            WATCH_PANIC -> if (phone.connected) phone.livePart.panic()
            WATCH_MIC -> if (phone.connected) phone.deckPart.mic()
            // A crown click on a bar key: its level a step up or down, as a drag would
            WATCH_LEVEL -> if (phone.connected) {
                val part = phone.deckPart
                watchLevel(part.deck, part.state, data.decodeToString())?.let { asked ->
                    asked.volume?.let { part.volume(asked.which, it) }
                    asked.step?.let { part.step(asked.which, it) }
                }
            }
        }
    }
}

/** Wakes the app when the watch writes, even with the app closed. */
class WatchListener : WearableListenerService() {
    override fun onMessageReceived(event: MessageEvent) {
        val path = event.path
        val data = event.data
        Handler(Looper.getMainLooper()).post { WatchBridge.heard(applicationContext, path, data) }
    }
}
