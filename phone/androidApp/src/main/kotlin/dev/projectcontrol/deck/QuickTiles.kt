// Quick Settings tiles (module 53), Android 7 and newer: Panic, Save clip, Mute everywhere,
// Focus and Desk sign. Each shows only what's true now: with no link to the PC, the tiles
// that need it say Not connected and can't be tapped. Panic only opens the app's question.
package dev.projectcontrol.deck

import android.annotation.SuppressLint
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.service.quicksettings.Tile as SystemTile
import android.service.quicksettings.TileService
import android.widget.Toast
import androidx.annotation.RequiresApi
import dev.projectcontrol.deck.ui.TILE_FOCUS
import dev.projectcontrol.deck.ui.TILE_SIGN
import dev.projectcontrol.deck.ui.Tile
import dev.projectcontrol.deck.ui.tileLook
import dev.projectcontrol.deck.ui.translate

@RequiresApi(24)
abstract class QuickTile(private val tile: Tile, private val icon: Int) : TileService() {
    override fun onStartListening() {
        super.onStartListening()
        show()
    }

    override fun onClick() {
        super.onClick()
        val phone = deck.phone
        when (tile) {
            Tile.Panic -> {
                phone.askPanic()
                openApp()
            }
            Tile.Clip -> phone.quick("clip", ::said)
            Tile.MuteEverywhere -> phone.quick("mute_everywhere", ::said)
            Tile.Focus -> {
                if (phone.focus == null) phone.startFocus(TILE_FOCUS)
                openApp()
            }
            Tile.DeskSign -> if (phone.deskSign == null) {
                phone.chooseDeskSign(TILE_SIGN)
                openApp()
            } else {
                phone.chooseDeskSign(null)
            }
        }
        show()
    }

    private fun said(words: String) {
        if (words.isNotBlank()) Toast.makeText(this, translate(words, deck.phone.language), Toast.LENGTH_SHORT).show()
    }

    private fun show() {
        val shown = qsTile ?: return
        val phone = deck.phone
        val look = tileLook(tile, phone.connected, phone.focus != null, phone.deskSign)
        val language = phone.language
        shown.label = translate(look.label, language)
        shown.icon = Icon.createWithResource(this, icon)
        shown.state = when {
            !look.usable -> SystemTile.STATE_UNAVAILABLE
            look.on -> SystemTile.STATE_ACTIVE
            else -> SystemTile.STATE_INACTIVE
        }
        if (Build.VERSION.SDK_INT >= 29) shown.subtitle = translate(look.subtitle, language)
        shown.contentDescription = listOf(look.label, look.subtitle).filter { it.isNotBlank() }.joinToString(", ") { translate(it, language) }
        shown.updateTile()
    }

    /** Open the app, closing the shade. Android 14 takes only a PendingIntent here. */
    @SuppressLint("StartActivityAndCollapseDeprecated")
    @Suppress("DEPRECATION")
    private fun openApp() {
        val intent = Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        if (Build.VERSION.SDK_INT >= 34) {
            startActivityAndCollapse(PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
        } else {
            startActivityAndCollapse(intent)
        }
    }
}

@RequiresApi(24)
class PanicTile : QuickTile(Tile.Panic, R.drawable.ic_tile_panic)

@RequiresApi(24)
class ClipTile : QuickTile(Tile.Clip, R.drawable.ic_tile_clip)

@RequiresApi(24)
class MuteTile : QuickTile(Tile.MuteEverywhere, R.drawable.ic_tile_mute)

@RequiresApi(24)
class FocusTile : QuickTile(Tile.Focus, R.drawable.ic_tile_focus)

@RequiresApi(24)
class SignTile : QuickTile(Tile.DeskSign, R.drawable.ic_tile_sign)

/** Tile classes exist only from Android 7, so nothing here touches them before that. */
object QuickTiles {
    /** Ask Android to show each tile again, after the link or the state changed. */
    fun refresh(context: Context) {
        if (Build.VERSION.SDK_INT < 24) return
        val all = listOf(PanicTile::class.java, ClipTile::class.java, MuteTile::class.java, FocusTile::class.java, SignTile::class.java)
        for (each in all) TileService.requestListeningState(context, ComponentName(context, each))
    }
}
