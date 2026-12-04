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
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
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
    val (back, front) = when (tally) {
        Tally.OnAir -> Midnight.live to Color.White
        Tally.Recording -> Midnight.liveLine to Color.White
        Tally.Ready -> Midnight.okLine to Color.White
        Tally.NoLink -> Midnight.surface3 to Midnight.text
        Tally.ObsClosed, Tally.OffAir -> Midnight.bg to Midnight.text2
    }
    val words = t(tally.words)
    Column(
        Modifier.fillMaxSize().background(back).safeDrawingPadding().padding(24.dp)
            .semantics { contentDescription = "$words: $scene" },
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(words, style = TextStyle(color = front, fontSize = 64.sp, fontWeight = FontWeight.SemiBold))
        BasicText(scene, style = TextStyle(color = front, fontSize = 22.sp))
        if (tally == Tally.NoLink) {
            BasicText(
                t("The phone can't reach your PC, so it can't say what's on air."),
                modifier = Modifier.padding(top = 12.dp),
                style = TextStyle(color = front, fontSize = 15.sp),
            )
        }
        Spacer(Modifier.size(40.dp))
        BasicText(
            t("Tally off"),
            style = TextStyle(color = front, fontSize = 15.sp),
            modifier = Modifier.heightIn(min = 44.dp).clickable(role = Role.Button, onClick = onOff).padding(12.dp),
        )
    }
}

/** The desk sign's words: fixed, so it never shows a meeting's name. */
val DESK_SIGNS = listOf("In a meeting", "Focus", "Free", "Back soon")

/** The desk sign (module 51): the phone faces the room and says whether to come in. */
@Composable
fun DeskSign(sign: String, onChange: (String?) -> Unit) {
    val (back, front) = when (sign) {
        "In a meeting" -> Midnight.live to Color.White
        "Focus" -> Midnight.accent to Color.White
        "Free" -> Midnight.okLine to Color.White
        else -> Midnight.surface3 to Midnight.text
    }
    Column(
        Modifier.fillMaxSize().background(back).safeDrawingPadding().padding(24.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BasicText(t(sign), style = TextStyle(color = front, fontSize = 56.sp, fontWeight = FontWeight.SemiBold))
        Spacer(Modifier.size(40.dp))
        androidx.compose.foundation.layout.Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            (DESK_SIGNS - sign).forEach { other ->
                BasicText(
                    t(other),
                    style = TextStyle(color = front, fontSize = 15.sp),
                    modifier = Modifier.heightIn(min = 44.dp).clickable(role = Role.Button) { onChange(other) }.padding(10.dp),
                )
            }
        }
        BasicText(
            t("Desk sign off"),
            style = TextStyle(color = front, fontSize = 15.sp),
            modifier = Modifier.heightIn(min = 44.dp).clickable(role = Role.Button) { onChange(null) }.padding(12.dp),
        )
    }
}
