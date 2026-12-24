// Quick Settings tiles (module 53), Android 7 and newer: Panic, Save clip, Mute everywhere,
// Focus, Desk sign, Mark and Next song; Android's own edit view picks which show. Each shows only what's true now: with no link to the PC, the tiles
// that need it reach it first, and with no PC paired can't be tapped. Panic only opens the
// app's question.
package dev.projectcontrol.deck

import android.annotation.SuppressLint
import android.app.PendingIntent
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
            Tile.Clip -> quick("clip")
            Tile.MuteEverywhere -> quick("mute_everywhere")
            Tile.Mark -> quick("mark")
            Tile.NextSong -> quick("next_song")
            Tile.Focus -> {
                if (phone.showPart.focus == null) phone.showPart.startFocus(TILE_FOCUS)
                openApp()
            }
            Tile.DeskSign -> if (phone.choices.deskSign == null) {
                phone.choices.chooseDeskSign(TILE_SIGN)
                openApp()
            } else {
                phone.choices.chooseDeskSign(null)
            }
        }
        show()
    }

    private fun quick(what: String) {
        deck.phone.reach({ sayNotReached(this) }) {
            deck.phone.quick(what, ::said)
            show()
        }
    }

    private fun said(words: String) {
        if (words.isNotBlank()) Toast.makeText(this, translate(words, deck.phone.choices.language), Toast.LENGTH_SHORT).show()
    }

    private fun show() {
        val shown = qsTile ?: return
        val phone = deck.phone
        val look = tileLook(tile, phone.connected, phone.showPart.focus != null, phone.choices.deskSign, phone.paired)
        val language = phone.choices.language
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

@RequiresApi(24)
class MarkTile : QuickTile(Tile.Mark, R.drawable.ic_tile_mark)

@RequiresApi(24)
class NextSongTile : QuickTile(Tile.NextSong, R.drawable.ic_tile_next)
