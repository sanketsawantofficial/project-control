// The live home screen widget, 4×2 (module 53): on air with its time, and the mic, as the PC last confirmed,
// with Save clip and Mute everywhere, and Open. With the app closed the link is closed too:
// a press reaches the PC first. If Android closes the app by force mid-stream, the last
// picture stays until Android's next redraw (30 minutes at most) or the next press. Panic is never on it: Panic always
// asks in the app first.
package dev.projectcontrol.deck

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.SystemClock
import android.view.View
import android.widget.RemoteViews
import android.widget.Toast
import dev.projectcontrol.deck.ui.translate
import dev.projectcontrol.deck.ui.widgetLiveSeconds
import dev.projectcontrol.deck.ui.widgetLook

class DeckWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        draw(context, manager, ids)
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        val what = when (intent.action) {
            CLIP -> "clip"
            MUTE -> "mute_everywhere"
            else -> return
        }
        val phone = context.deck.phone
        val done = goAsync()
        phone.reach({ sayNotReached(context); done.finish() }) {
            phone.quick(what) { words ->
                if (words.isNotBlank()) Toast.makeText(context, translate(words, phone.choices.language), Toast.LENGTH_SHORT).show()
            }
            done.finish()
        }
        Widgets.refreshAll(context) // a stale picture from a closed app goes at once
    }

    companion object {
        private const val CLIP = "dev.projectcontrol.deck.widget.CLIP"
        private const val MUTE = "dev.projectcontrol.deck.widget.MUTE"

        /** Draw every placed widget again, from what the PC last confirmed. */
        fun refresh(context: Context) {
            val manager = AppWidgetManager.getInstance(context) ?: return
            val ids = manager.getAppWidgetIds(ComponentName(context, DeckWidget::class.java))
            if (ids.isNotEmpty()) draw(context, manager, ids)
        }

        private fun draw(context: Context, manager: AppWidgetManager, ids: IntArray) {
            val phone = context.deck.phone
            val look = widgetLook(phone.connected, phone.deckPart.state, phone.deckPart.alerts.values.firstOrNull(), phone.paired)
            val language = phone.choices.language
            val views = RemoteViews(context.packageName, R.layout.widget_deck)
            views.setTextViewText(R.id.widget_title, translate(look.title, language))
            views.setTextViewText(R.id.widget_line, translate(look.line, language))
            // The time on air (final design's live widget): Android's own clock counts on
            // from when the PC says the stream started, so the widget needs no redraws
            val seconds = if (phone.connected) widgetLiveSeconds(phone.deckPart.state, System.currentTimeMillis() / 1000) else null
            views.setViewVisibility(R.id.widget_time, if (seconds != null) View.VISIBLE else View.GONE)
            if (seconds != null) {
                views.setChronometer(R.id.widget_time, SystemClock.elapsedRealtime() - seconds * 1000, null, true)
            } else {
                views.setChronometer(R.id.widget_time, SystemClock.elapsedRealtime(), null, false)
            }
            val shown = if (look.buttons) View.VISIBLE else View.GONE
            views.setViewVisibility(R.id.widget_clip, shown)
            views.setViewVisibility(R.id.widget_mute, shown)
            views.setTextViewText(R.id.widget_clip, translate("Save clip", language))
            views.setTextViewText(R.id.widget_mute, translate("Mute everywhere", language))
            views.setTextViewText(R.id.widget_open, translate("Open", language))
            views.setOnClickPendingIntent(R.id.widget_clip, press(context, CLIP))
            views.setOnClickPendingIntent(R.id.widget_mute, press(context, MUTE))
            views.setOnClickPendingIntent(R.id.widget_open, openApp(context))
            manager.updateAppWidget(ids, views)
        }

        private fun press(context: Context, action: String): PendingIntent =
            PendingIntent.getBroadcast(
                context, action.hashCode(),
                Intent(context, DeckWidget::class.java).setAction(action),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
    }
}
