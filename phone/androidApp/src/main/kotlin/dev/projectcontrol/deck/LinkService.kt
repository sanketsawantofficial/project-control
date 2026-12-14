// The notification while live (module 53). It keeps the one link to the PC open with the
// window closed, so the tiles and Mic Guard's buzz keep working, and says only what the PC
// confirmed. It ends when the PC says the stream is over, or on Stop.
package dev.projectcontrol.deck

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.widget.Toast
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import dev.projectcontrol.deck.ui.endsBackgroundLink
import dev.projectcontrol.deck.ui.liveNotice
import dev.projectcontrol.deck.ui.micMuted as micState
import dev.projectcontrol.deck.ui.translate

class LinkService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private var shown: List<String>? = null
    private val look = Runnable { follow() }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        running = true
        starting = false
        if (Build.VERSION.SDK_INT >= 26) {
            val channel = NotificationChannel(CHANNEL, translate("While live", deck.phone.choices.language), NotificationManager.IMPORTANCE_LOW)
            channel.setSound(null, null) // never a sound
            channel.setShowBadge(false)
            getSystemService(NotificationManager::class.java)?.createNotificationChannel(channel)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val phone = deck.phone
        when (intent?.action) {
            MIC -> phone.deckPart.mic()
            CLIP -> phone.quick("clip") { said -> Toast.makeText(this, translate(said, phone.choices.language), Toast.LENGTH_SHORT).show() }
            STOP -> return finish().let { START_NOT_STICKY }
        }
        val type = if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE else 0
        ServiceCompat.startForeground(this, ID, notice(), type)
        main.removeCallbacks(look)
        main.postDelayed(look, LOOK_EVERY_MS)
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        running = false
        starting = false
        main.removeCallbacks(look)
        super.onDestroy()
    }

    /** Since when the PC has been out of reach, or 0 while connected. */
    private var lostSince = 0L

    /** Every 2 s: end once the stream is over, or after 10 minutes without the PC; keep
     *  the link trying meanwhile; show what's true now. */
    private fun follow() {
        val phone = deck.phone
        if (endsBackgroundLink(phone.connected, phone.deckPart.state)) return finish()
        val now = android.os.SystemClock.elapsedRealtime()
        if (phone.connected) {
            lostSince = 0
        } else {
            if (lostSince == 0L) lostSince = now
            if (now - lostSince >= GIVE_UP_MS) return finish()
            phone.startIfNeeded() // closed by a race with the window: reach the PC again
        }
        val words = words()
        if (words != shown) {
            getSystemService(NotificationManager::class.java)?.notify(ID, notice())
        }
        main.postDelayed(look, LOOK_EVERY_MS)
    }

    private fun words(): List<String> {
        val phone = deck.phone
        val (title, line) = liveNotice(phone.connected, phone.deckPart.state, phone.deckPart.alerts.values.firstOrNull())
        return listOf(title, line)
    }

    private fun notice(): android.app.Notification {
        val phone = deck.phone
        val words = words()
        shown = words
        val language = phone.choices.language
        val open = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val builder = NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(translate(words[0], language))
            .setContentText(translate(words[1], language))
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC) // on the lock screen too
        // Buttons only while the PC can hear them. Never Panic: it can't be one tap here.
        if (phone.connected) {
            // From the mic's state, not the line shown: during Mic Guard's warning the line
            // is the warning, and Unmute is what it needs
            val mic = micState(phone.deckPart.state)
            if (mic != null) builder.addAction(0, translate(if (mic) "Unmute" else "Mute", language), action(MIC))
            builder.addAction(0, translate("Save clip", language), action(CLIP))
        }
        builder.addAction(0, translate("Stop", language), action(STOP))
        return builder.build()
    }

    private fun action(name: String): PendingIntent =
        PendingIntent.getService(this, name.hashCode(), Intent(this, LinkService::class.java).setAction(name), PendingIntent.FLAG_IMMUTABLE)

    /** The notification goes; with the window closed the link closes too. */
    private fun finish() {
        main.removeCallbacks(look)
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
        if (!deck.phone.windowShown) deck.phone.stop()
    }

    companion object {
        private const val CHANNEL = "live"
        private const val ID = 1
        private const val LOOK_EVERY_MS = 2000L
        /** Ten minutes without the PC, and the notification and its link give up. */
        private const val GIVE_UP_MS = 10 * 60_000L
        private const val MIC = "mic"
        private const val CLIP = "clip"
        private const val STOP = "stop"

        /** Running now: the window leaves the link open when it closes. */
        @Volatile
        var running = false
            private set

        /** Asked to start, not running yet: the window mustn't close the link meanwhile. */
        @Volatile
        private var starting = false

        /** The notification holds the link: the window leaves it open when it closes. */
        val holdsLink: Boolean get() = running || starting

        /** Only from the window while it's on screen (Android 12 allows no other start). */
        fun start(context: Context) {
            if (holdsLink) return
            starting = true
            ContextCompat.startForegroundService(context, Intent(context, LinkService::class.java))
        }
    }
}
