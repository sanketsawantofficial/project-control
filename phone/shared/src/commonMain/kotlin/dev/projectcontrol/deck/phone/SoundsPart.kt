// The sound board on the phone (plan 5.23): the PC's sounds, and playing, stopping and
// Test mode, which the PC confirms.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.ui.BoardSound
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

class SoundsPart(private val outbox: Outbox) {
    var sounds: List<BoardSound> by mutableStateOf(emptyList())
        private set

    fun playSound(id: String) = outbox.send(ToPc.Sound(id))

    fun stopSound() = outbox.send(ToPc.SoundStop)

    fun soundTest(on: Boolean) = outbox.send(ToPc.SoundTest(on))

    /** The PC's `sounds` message: the board, in order; a sound without an id is left out. */
    fun heard(message: JsonObject) {
        sounds = (message["sounds"] as? JsonArray).orEmpty().mapNotNull { item ->
            val sound = item as? JsonObject ?: return@mapNotNull null
            val id = (sound["id"] as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
            BoardSound(
                id,
                (sound["name"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
                (sound["group"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
            )
        }
    }
}
