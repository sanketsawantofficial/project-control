// The tally light (module 51): a phone near the camera says, for one scene, whether it's
// on air, ready (Studio Mode's preview), recording, or none of those. Only from what OBS
// confirmed: with no link it says NO LINK, never Off air (build guide, section 9).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

/** What the tally shows, in the order that wins. */
enum class Tally(val words: String) {
    NoLink("NO LINK"),
    ObsClosed("OBS is closed"),
    OnAir("On air"),
    Recording("REC"),
    Ready("Ready"),
    OffAir("Off air"),
}

/**
 * The tally for [scene]: On air when it's OBS's program scene and the stream is live; REC
 * when it's the program scene and OBS is only recording; Ready when it's Studio Mode's
 * preview; otherwise Off air. `linked`: the phone can reach its PC.
 */
fun tallyState(scene: String, state: JsonObject?, linked: Boolean): Tally {
    if (!linked || state == null) return Tally.NoLink
    if ((state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return Tally.ObsClosed
    fun yes(name: String) = (state[name] as? JsonPrimitive)?.booleanOrNull == true
    fun named(name: String) = (state[name] as? JsonPrimitive)?.contentOrNull
    val program = named("scene") == scene
    return when {
        program && yes("live") -> Tally.OnAir
        program && yes("recording") -> Tally.Recording
        named("preview") == scene -> Tally.Ready
        else -> Tally.OffAir
    }
}

@Composable
fun TallyScreen(scene: String, tally: Tally, onOff: () -> Unit) {
    // The final design's tally (board "Phone job: tally light"): Panic red on air, a deep
    // green with mint words when ready, black off air; the word in capitals, spaced
    val (back, front) = when (tally) {
        Tally.OnAir -> Midnight.panic to Color.White
        Tally.Recording -> Midnight.liveLine to Color.White
        Tally.Ready -> Midnight.okLine to Midnight.okText
        Tally.NoLink -> Midnight.surface3 to Midnight.text
        Tally.ObsClosed, Tally.OffAir -> Midnight.bg to Midnight.text2
    }
    val words = t(tally.words).uppercase()
    val buttons = rememberButtonsShown()
    Column(
        Modifier.fillMaxSize().background(back).tapToShow(buttons).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(words, Modifier.saysOnly("$words: $scene"), style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = 64.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 2.sp, textAlign = TextAlign.Center))
        BasicText(scene, Modifier.clearAndSetSemantics {}, style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.titleS))
        if (tally == Tally.NoLink) {
            BasicText(
                t("The phone can't reach your PC, so it can't say what's on air."),
                modifier = Modifier.padding(top = Space.x3),
                style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.bodyL, textAlign = TextAlign.Center),
            )
        }
        Spacer(Modifier.size(40.dp))
        BasicText(
            t("Tally off"),
            style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.bodyL),
            modifier = Modifier.heightIn(min = 44.dp).hideable(buttons.value, onOff).padding(Space.x3),
        )
    }
}

/** The light's and the sign's buttons hide after 3 s so the screen is only the light; a tap shows them again. */
const val BUTTONS_HIDE_AFTER = 3000L

@Composable
private fun rememberButtonsShown(): androidx.compose.runtime.MutableState<Boolean> {
    val shown = androidx.compose.runtime.remember { androidx.compose.runtime.mutableStateOf(true) }
    androidx.compose.runtime.LaunchedEffect(shown.value) {
        if (shown.value) {
            kotlinx.coroutines.delay(BUTTONS_HIDE_AFTER)
            shown.value = false
        }
    }
    return shown
}

/** Anywhere on the screen: show the buttons again (no ripple: the light stays still). */
private fun Modifier.tapToShow(shown: androidx.compose.runtime.MutableState<Boolean>): Modifier =
    clickable(
        interactionSource = androidx.compose.foundation.interaction.MutableInteractionSource(),
        indication = null,
        onClickLabel = "Show buttons",
    ) { shown.value = true }

/** A button that keeps its place while hidden, and works only while shown. */
private fun Modifier.hideable(shown: Boolean, onClick: () -> Unit): Modifier =
    alpha(if (shown) 1f else 0f).then(if (shown) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier)

/** The desk sign's words: fixed, so it never shows a meeting's name. */
val DESK_SIGNS = listOf("In a meeting", "Focus", "Free", "Back soon")

/** The desk sign (module 51): the phone faces the room and says whether to come in. */
@Composable
fun DeskSign(sign: String, onChange: (String?) -> Unit) {
    val (back, front) = when (sign) {
        "In a meeting" -> Midnight.live to Color.White
        "Focus" -> Midnight.accent to Midnight.onAccent
        "Free" -> Midnight.okLine to Color.White
        else -> Midnight.surface3 to Midnight.text
    }
    val buttons = rememberButtonsShown()
    Column(
        Modifier.fillMaxSize().background(back).tapToShow(buttons).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(t(sign), style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = 56.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center))
        Spacer(Modifier.size(40.dp))
        androidx.compose.foundation.layout.Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            (DESK_SIGNS - sign).forEach { other ->
                BasicText(
                    t(other),
                    style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.bodyL),
                    modifier = Modifier.heightIn(min = 44.dp).hideable(buttons.value) { onChange(other) }.padding(Space.x3),
                )
            }
        }
        BasicText(
            t("Desk sign off"),
            style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.bodyL),
            modifier = Modifier.heightIn(min = 44.dp).hideable(buttons.value) { onChange(null) }.padding(Space.x3),
        )
    }
}
