// The check before going live (module 48): problems first, each with its one-tap fix;
// Fix the safe ones; passing checks folded away; then a countdown the person can cancel.
// On air shows only after OBS says the stream started (CLAUDE.md: never guess).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.platform.testTag
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.layout.fillMaxWidth
import kotlinx.coroutines.delay
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** One problem from the PC's check (pc/core/src/precheck.rs). */
data class CheckItem(val id: String, val words: String, val fix: String?, val fixWords: String?)

/** The fixes the PC makes together for Fix the safe ones (pc/core/src/hub.rs SAFE_FIXES). */
val SAFE_FIXES = setOf("unmute", "replay", "micguard")

/** How many problems Fix the safe ones would put right. */
fun safeFixes(problems: List<CheckItem>): Int = problems.count { it.fix in SAFE_FIXES }

/** OBS says this canvas's stream is live: the main one, or the vertical one. */
fun onAir(state: JsonObject, vertical: Boolean): Boolean {
    val canvas = if (vertical) state["vertical"] as? JsonObject ?: return false else state
    return (canvas["live"] as? JsonPrimitive)?.contentOrNull == "true"
}

/** The countdown choices, in seconds; 0 is Off. */
val COUNTDOWNS = listOf(0, 3, 5, 10)

/** Where the check stands on the phone. */
sealed interface GoLive {
    /** Showing the check. */
    data object Checking : GoLive

    /** Counting down: the stream hasn't been asked to start yet, so Cancel is safe. */
    data class Counting(val left: Int) : GoLive

    /** Asked OBS to start; waiting for OBS to say it has. */
    data object Starting : GoLive

    /** Asked a while ago and OBS still hasn't said it's on air. */
    data object Slow : GoLive
}

/** The check's mic test: listening now, or what the PC heard. */
sealed interface MicTest {
    data object Listening : MicTest

    data class Heard(val ok: Boolean, val words: String) : MicTest
}

/** How long the mic test listens: the PC's own count is the one that counts. */
const val MIC_TEST_SECONDS = 5

/** Whether the check can offer the mic test: OBS is open and has an unmuted mic. */
fun canTestMic(problems: List<CheckItem>): Boolean = problems.none { it.id == "obs" || it.id == "mic" }

@Composable
fun CheckScreen(
    name: String,
    problems: List<CheckItem>,
    passed: List<String>,
    stage: GoLive,
    countdown: Int,
    onCountdown: (Int) -> Unit,
    onFix: (Int) -> Unit,
    onFixSafe: () -> Unit,
    onGoLive: () -> Unit,
    onCancelCountdown: () -> Unit,
    onClose: () -> Unit,
    /** The mic test (flow review item 44): null until it runs, and its Test my mic. */
    micTest: MicTest? = null,
    onTestMic: () -> Unit = {},
) {
    when (stage) {
        is GoLive.Counting -> return Counting(stage.left, onCancelCountdown)
        GoLive.Starting -> return Big(
            t("Going live…"), t("Waiting for OBS to say you're on air."),
            Midnight.bg, Midnight.text, "Close", onClose,
        )
        GoLive.Slow -> return Big(
            t("Still waiting for OBS"), t("OBS hasn't said you're on air yet. Look at OBS: the stream may still be connecting, or it may not have started."),
            Midnight.bg, Midnight.text, "Close", onClose,
        )
        GoLive.Checking -> Unit
    }
    if (problems.any { it.id == "obs" }) {
        return Big(t("OBS is closed"), t("Open OBS on your PC, then try again."), Midnight.bg, Midnight.text, "Close", onClose)
    }
    var showPassed by remember { mutableStateOf(false) }
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        BasicText(name, style = TextRole.mutedL)
        val title = if (problems.isEmpty()) t("All clear") else t("Before you go live")
        BasicText(title, style = TextRole.pageTitle)
        problems.forEachIndexed { index, problem ->
            Column(
                Modifier.background(Midnight.surface1, Shapes.m).padding(Space.x4),
                verticalArrangement = Arrangement.spacedBy(Space.x3),
            ) {
                BasicText("! " + t(problem.words), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.warnText, fontSize = Type.bodyL, lineHeight = 22.sp))
                if (problem.fixWords != null) Button(problem.fixWords, Midnight.surface3, Midnight.text) { onFix(index) }
            }
        }
        val safe = safeFixes(problems)
        if (safe >= 2) Button(t("Fix the safe ones") + " ($safe)", Midnight.accent, Midnight.onAccent, onFixSafe)
        if (canTestMic(problems)) MicTestCard(micTest, onTestMic)
        // Your note from After the stream › Next time: never folded away
        notesIn(passed).forEach { note ->
            BasicText(
                note,
                Modifier.background(Midnight.surface1, Shapes.m).padding(Space.x4),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, lineHeight = 22.sp),
            )
        }
        if (passed.isNotEmpty()) {
            // Drawn marks, not typed tick and arrow characters (plan 5.21): they look the same on every phone
            val label = t("Checks passed") + ": ${passed.size}"
            androidx.compose.foundation.layout.Row(
                Modifier.heightIn(min = 44.dp).clickable(role = Role.Button) { showPassed = !showPassed },
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.x2),
            ) {
                Icon("check", Midnight.okText, 20.dp)
                BasicText(label, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.okText, fontSize = Type.bodyL))
                Icon("down", Midnight.okText, 20.dp, Modifier.then(if (showPassed) Modifier.rotate(180f) else Modifier))
            }
            if (showPassed) passed.forEach { words ->
                androidx.compose.foundation.layout.Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    Icon("check", Midnight.text2, 18.dp, Modifier.padding(top = Space.x1))
                    BasicText(t(words), style = TextRole.mutedL.copy(lineHeight = 21.sp))
                }
            }
        }
        BasicText(
            t("Windows pop-ups: turn on Do not disturb so they don't show on stream."),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text3, fontSize = Type.body, lineHeight = 20.sp),
        )
        BasicText(t("Count down"), style = TextRole.muted)
        Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            COUNTDOWNS.forEach { seconds ->
                val chosen = seconds == countdown
                val words = if (seconds == 0) t("Off") else "$seconds s"
                Box(
                    Modifier.weight(1f).heightIn(min = 44.dp)
                        .background(if (chosen) Midnight.chosenFill else Midnight.surface2, Shapes.m)
                        .semantics { selected = chosen }
                        .clickable(role = Role.RadioButton) { onCountdown(seconds) },
                    contentAlignment = Alignment.Center,
                ) {
                    androidx.compose.foundation.layout.Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x1)) {
                        if (chosen) Icon("check", Midnight.onChosen, 18.dp)
                        BasicText(
                            words,
                            style = TextStyle(fontFamily = AppFonts.sans, color = if (chosen) Midnight.onChosen else Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold),
                        )
                    }
                }
            }
        }
        // With something to fix, the fixes above lead: Go live anyway is there, but quiet
        if (problems.isEmpty()) Button("Go live", Midnight.accent, Midnight.onAccent, onGoLive)
        else Button("Go live anyway", Midnight.surface2, Midnight.text, onGoLive)
        Button("Not now", Midnight.surface2, Midnight.text, onClose)
    }
}

/** The countdown: one big number and a big Cancel. Nothing has been sent to OBS yet. */
@Composable
private fun Counting(left: Int, onCancel: () -> Unit) {
    val going = t("Going live in")
    Column(
        Modifier.fillMaxSize().background(Midnight.bg).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        BasicText(going, Modifier.clearAndSetSemantics {}, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.titleS))
        BasicText("$left", Modifier.saysOnly("$going $left"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = 120.sp, fontWeight = FontWeight.Bold))
        Box(Modifier.padding(top = Space.x7)) { Button("Cancel", Midnight.surface2, Midnight.text, onCancel) }
    }
}

@Composable
private fun Big(title: String, words: String, back: Color, front: Color, action: String, onAction: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(back).safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Space.x6),
        verticalArrangement = Arrangement.spacedBy(Space.x4, Alignment.CenterVertically),
    ) {
        BasicText(title, style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.titleL, fontWeight = FontWeight.SemiBold))
        BasicText(words, style = TextRole.mutedL.copy(lineHeight = 22.sp))
        Button(action, Midnight.surface2, Midnight.text, onAction)
    }
}

/** How the PC starts the note from After the stream › Next time, in the check's passed lines. */
const val NOTE_FROM_LAST_TIME = "Your note from last time: "

/** The person's own notes among the passed lines: shown as they wrote them, never folded. */
fun notesIn(passed: List<String>): List<String> = passed.filter { it.startsWith(NOTE_FROM_LAST_TIME) }

/**
 * Test my mic: the PC listens to OBS's mic level for 5 seconds while you say a few
 * words, then says how it sounded. Only the level is read; nothing is recorded.
 */
@Composable
private fun MicTestCard(test: MicTest?, onTest: () -> Unit) {
    Column(
        Modifier.fillMaxWidth().background(Midnight.surface1, Shapes.m).padding(Space.x4).testTag("mic-test"),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        BasicText(t("Test your mic"), style = TextRole.heading)
        when (test) {
            null -> {
                BasicText(t("Say a few words for 5 seconds. Only the level is checked; nothing is recorded."), style = TextRole.muted.copy(lineHeight = 20.sp))
                Button("Test my mic", Midnight.surface3, Midnight.text, onTest)
            }
            MicTest.Listening -> {
                var left by remember { mutableStateOf(MIC_TEST_SECONDS) }
                LaunchedEffect(Unit) {
                    while (left > 1) {
                        delay(1_000)
                        left -= 1
                    }
                }
                val words = t("Listening. Say a few words…") + " $left"
                BasicText(
                    words,
                    Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                    style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium),
                )
            }
            is MicTest.Heard -> {
                Row(
                    Modifier.semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
                    verticalAlignment = Alignment.Top,
                    horizontalArrangement = Arrangement.spacedBy(Space.x2),
                ) {
                    Icon(if (test.ok) "check" else "close", if (test.ok) Midnight.okText else Midnight.warnText, 20.dp, Modifier.padding(top = Space.x1))
                    BasicText(t(test.words), style = TextRole.bodyL.copy(lineHeight = 22.sp))
                }
                Button("Test again", Midnight.surface3, Midnight.text, onTest)
            }
        }
    }
}

