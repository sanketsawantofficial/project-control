// Feel and sound (final design, "Phone: feel and sound"): how strong the tick is when a key
// is touched, key sounds, whether keys move when pressed, and how long to hold. Ticks use
// Android's own key feedback, so each phone feels as good as it can, and a phone that can't
// tick gently gives none rather than a buzz.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.JsonObject

/** The tick when a key is touched. */
enum class Tick(val words: String) {
    Off("Off"),
    Light("Light"),
    Strong("Strong"),
}

/** How long to hold a hold-to-use key, or for what a key does. */
enum class HoldTime(val words: String, val ms: Long) {
    Short("Short", 300),
    Normal("Normal", Final.LONG_PRESS_MS),
    Long("Long", 700),
}

/** Key sounds, but never while the mic is on: the stream would hear them. With no OBS
 *  there is no mic to hear them. */
fun keySoundNow(sounds: Boolean, state: JsonObject?): Boolean = sounds && micMuted(state) != false

/** What a touch does: the tick, the sound, and whether the key moves. The app gives the
 *  tick and the sound; a key calls [touched]. */
class Feel(
    val tick: Tick = Tick.Light,
    val sounds: Boolean = false,
    val move: Boolean = true,
    private val onTouch: (Tick, Boolean) -> Unit = { _, _ -> },
) {
    fun touched() = onTouch(tick, sounds)
    /** A bar passing its saved level (Edit deck's Saved level): a stronger tick, unless ticks are off. */
    fun saved() = onTouch(if (tick == Tick.Off) Tick.Off else Tick.Strong, sounds)
}

val LocalFeel = staticCompositionLocalOf { Feel() }

/** The phone's own touch timings, with the hold time picked in Feel and sound. */
class HoldConfiguration(private val base: ViewConfiguration, private val holdMs: Long) : ViewConfiguration by base {
    override val longPressTimeoutMillis: Long get() = holdMs
}

/** Try me (final design): a key that does nothing but feel and sound as the deck's keys
 *  do, with the choices made just now. */
@Composable
fun TryMeKey() {
    val feel = LocalFeel.current
    val touch = remember { MutableInteractionSource() }
    val pressed by touch.collectIsPressedAsState()
    var tries by remember { mutableIntStateOf(0) }
    LaunchedEffect(pressed) { if (pressed) feel.touched() }
    val down = if (pressed && feel.move && LocalEffects.current) 4.dp else 0.dp
    Box(
        Modifier
            .padding(top = Space.x2)
            .size(width = 120.dp, height = 88.dp)
            .offset(y = down)
            .background(Midnight.surface2, RoundedCornerShape(Final.radiusKey * Midnight.keyRound))
            .clickable(interactionSource = touch, indication = null, role = Role.Button) { tries++ },
        contentAlignment = Alignment.Center,
    ) {
        BasicText(if (tries == 0) t("Try me") else t("Tried") + " $tries", style = TextRole.label)
    }
}
