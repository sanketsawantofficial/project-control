// The home screen widgets beside the live one (final design, "Home screen widgets"): a 2×2
// mic, a 2×2 four keys and a 4×1 health line. Each shows what the PC last confirmed; with
// no link it says Not connected and offers only Open. Panic is never on a widget: Open
// takes you to it, where it asks first.
package dev.projectcontrol.deck

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.view.View
import android.widget.RemoteViews
import android.widget.Toast
import dev.projectcontrol.deck.ui.WIDGET_KEYS
import dev.projectcontrol.deck.ui.healthLine
import dev.projectcontrol.deck.ui.micWidgetLook
import dev.projectcontrol.deck.ui.translate
import dev.projectcontrol.deck.ui.widgetKeys

/** Opens the app on the deck, where Panic is. */
internal fun openApp(context: Context): PendingIntent {
    val open = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
    return PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
}

/** A press on a widget's button, sent back to that widget's own receiver. */
internal fun widgetPress(context: Context, receiver: Class<*>, action: String, code: Int, key: String? = null): PendingIntent =
    PendingIntent.getBroadcast(
        context, code,
        Intent(context, receiver).setAction(action).apply { if (key != null) putExtra(KEY_ID, key) },
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

private const val KEY_ID = "dev.projectcontrol.deck.widget.KEY_ID"

/** Every home screen widget drawn again, from what the PC last confirmed. */
object Widgets {
    fun refreshAll(context: Context) {
        DeckWidget.refresh(context)
        refresh(context, MicWidget::class.java, MicWidget::draw)
        refresh(context, KeysWidget::class.java, KeysWidget::draw)
        refresh(context, HealthWidget::class.java, HealthWidget::draw)
    }

    private fun refresh(context: Context, type: Class<*>, draw: (Context, AppWidgetManager, IntArray) -> Unit) {
        val manager = AppWidgetManager.getInstance(context) ?: return
        val ids = manager.getAppWidgetIds(ComponentName(context, type))
        if (ids.isNotEmpty()) draw(context, manager, ids)
    }
}

class MicWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context, manager, ids)

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action != MIC) return
        val phone = context.deck.phone
        // Mute or unmute the mic in OBS, as the live notification's button does
        if (!phone.connected || !phone.deckPart.mic()) {
            Toast.makeText(context, translate("Not connected", phone.choices.language), Toast.LENGTH_SHORT).show()
        }
        Widgets.refreshAll(context)
    }

    companion object {
        private const val MIC = "dev.projectcontrol.deck.widget.MIC"

        fun draw(context: Context, manager: AppWidgetManager, ids: IntArray) {
            val phone = context.deck.phone
            val language = phone.choices.language
            val look = micWidgetLook(phone.connected, phone.deckPart.state)
            val views = RemoteViews(context.packageName, R.layout.widget_mic)
            views.setTextViewText(R.id.mic_line, translate(look.line, language))
            views.setViewVisibility(R.id.mic_button, if (look.button != null) View.VISIBLE else View.GONE)
            look.button?.let { views.setTextViewText(R.id.mic_button, translate(it, language)) }
            views.setOnClickPendingIntent(R.id.mic_button, widgetPress(context, MicWidget::class.java, MIC, 1))
            views.setTextViewText(R.id.mic_open, translate("Open", language))
            views.setOnClickPendingIntent(R.id.mic_open, openApp(context))
            manager.updateAppWidget(ids, views)
        }
    }
}

class KeysWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context, manager, ids)

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action != PRESS) return
        val phone = context.deck.phone
        val id = intent.getStringExtra(KEY_ID) ?: return
        // Only a key the widget shows now: a stale button never runs a key that moved away
        val key = widgetKeys(phone.deckPart.deck).firstOrNull { it.id == id }
        if (!phone.connected || key == null) {
            Toast.makeText(context, translate("Not connected", phone.choices.language), Toast.LENGTH_SHORT).show()
        } else {
            phone.deckPart.press(key)
        }
        Widgets.refreshAll(context)
    }

    companion object {
        private const val PRESS = "dev.projectcontrol.deck.widget.PRESS"
        private val KEYS = intArrayOf(R.id.key_0, R.id.key_1, R.id.key_2, R.id.key_3)

        fun draw(context: Context, manager: AppWidgetManager, ids: IntArray) {
            val phone = context.deck.phone
            val language = phone.choices.language
            val keys = if (phone.connected) widgetKeys(phone.deckPart.deck) else emptyList()
            val views = RemoteViews(context.packageName, R.layout.widget_keys)
            val empty = keys.isEmpty()
            views.setViewVisibility(R.id.keys_grid, if (empty) View.GONE else View.VISIBLE)
            views.setViewVisibility(R.id.keys_empty, if (empty) View.VISIBLE else View.GONE)
            views.setTextViewText(
                R.id.keys_line,
                translate(if (!phone.connected) "Not connected" else "No keys show on Widgets. On the PC, a key's menu has Show on.", language),
            )
            views.setTextViewText(R.id.keys_open, translate("Open", language))
            views.setOnClickPendingIntent(R.id.keys_open, openApp(context))
            for (slot in 0 until WIDGET_KEYS) {
                val key = keys.getOrNull(slot)
                views.setViewVisibility(KEYS[slot], if (key != null) View.VISIBLE else View.INVISIBLE)
                if (key != null) {
                    views.setTextViewText(KEYS[slot], key.label)
                    views.setOnClickPendingIntent(KEYS[slot], widgetPress(context, KeysWidget::class.java, PRESS, 10 + slot, key.id))
                }
            }
            manager.updateAppWidget(ids, views)
        }
    }
}

class HealthWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context, manager, ids)

    companion object {
        fun draw(context: Context, manager: AppWidgetManager, ids: IntArray) {
            val phone = context.deck.phone
            val line = healthLine(phone.connected, phone.deckPart.state, phone.deckPart.alerts)
            val views = RemoteViews(context.packageName, R.layout.widget_health)
            views.setTextViewText(R.id.health_line, translate(line.words, phone.choices.language))
            // Amber for a warning, green for a healthy stream, grey otherwise
            val healthy = line.words == "Stream looks healthy"
            val colour = when {
                line.warning -> 0xFFFFD27A.toInt()
                healthy -> 0xFF74E3B2.toInt()
                else -> 0xFF8A8A92.toInt()
            }
            views.setTextColor(R.id.health_dot, colour)
            views.setOnClickPendingIntent(R.id.health_root, openApp(context))
            manager.updateAppWidget(ids, views)
        }
    }
}
