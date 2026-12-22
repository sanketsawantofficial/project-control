// Mic Guard's warnings over the deck, with the voice meter.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.platform.testTag

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.unit.offset
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.model.DOUBLE_TAP
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.LONG_PRESS
import dev.projectcontrol.deck.model.SHIFT
import dev.projectcontrol.deck.model.shifted
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Tone
import dev.projectcontrol.deck.model.keyState
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.foundation.layout.offset
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.contentOrNull

/**
 * Mic Guard's news beside its alerts, from the PC: the call program when Windows' mic is
 * muted in a call (Teams, Zoom), "your voice right now" in dB while it warns, and how to
 * say "I'm quiet on purpose" for a silent mic. A sound level only; nothing is recorded.
 */
class GuardNow(val app: String? = null, val db: Float? = null, val onQuiet: () -> Unit = {})

// Not static: only the alert redraws as the level moves, never the whole deck
val LocalGuardNow = compositionLocalOf { GuardNow() }

/** Where Mic Guard's warning or Levels ends over the deck, in the window's pixels (0: nothing
 *  covers it). A key above it is hidden from TalkBack, as it takes no tap (plan 5.20). */
val LocalCoverBottom = compositionLocalOf { 0f }

/** The app's name, version and maker, from product.toml through the Android build (plan 6.82). */
data class AboutApp(
    val name: String = "",
    val version: String = "",
    val publisher: String = "",
    /** Updated from this version: the Updated card shows once (plan 6.94). */
    val updatedFrom: String? = null,
    val onWhatsNew: () -> Unit = {},
    val onUpdateSeen: () -> Unit = {},
    /** Share this phone's own log (plan 6.74). */
    val onShareLog: () -> Unit = {},
    /** Share a report of a problem (plan 10.5): what they did, what happened, and whether
     *  this phone's log goes with it. */
    val onReport: (String, String, Boolean) -> Unit = { _, _, _ -> },
)
val LocalAbout = compositionLocalOf { AboutApp() }

/** The sign-off (owner, 12 Dec): the same words as the PC's About and the website. */
fun signOff(publisher: String): String = "Made with the love of the universe, by $publisher"

/** How full the voice meter is: -60 dB (nothing) to 0 dB (loudest), 0 to 1. */
fun voiceFraction(db: Float?): Float = if (db == null) 0f else ((db + 60f) / 60f).coerceIn(0f, 1f)

/** What the voice meter says, so it never relies on colour or length alone. */
fun voiceWords(db: Float?, talkingLine: Float = -40f): String = when {
    db == null || db <= -59f -> "No sound"
    db >= talkingLine -> "Talking"
    else -> "Quiet"
}

/** A warning in words, on Panic's red so it can't be missed, with what can be done now. */
@Composable
internal fun AlertBanner(words: String, onMeantIt: (() -> Unit)?, onUnmute: (() -> Unit)?, onPause: () -> Unit, onMicSettings: (() -> Unit)? = null, meter: Boolean = true) {
    val guard = LocalGuardNow.current
    val silent = onMicSettings != null
    val call = onUnmute != null && guard.app != null
    val shown = t(words)
    // Unmuting… until the PC clears the warning (OBS said the mic is on), or 2 s pass
    var unmuting by remember(words) { mutableStateOf(false) }
    LaunchedEffect(unmuting) {
        if (unmuting) {
            kotlinx.coroutines.delay(2000)
            unmuting = false
        }
    }
    // A silent mic's Check again: Listening… until OBS hears the mic (the PC clears the
    // alert), or Didn't work after 10 s. Never guessed: only the PC says it's back.
    var listening by remember(words) { mutableStateOf(false) }
    var didntWork by remember(words) { mutableStateOf(false) }
    LaunchedEffect(listening) {
        if (listening) {
            kotlinx.coroutines.delay(10_000)
            listening = false
            didntWork = true
        }
    }
    Column(
        Modifier
            .fillMaxWidth()
            .padding(top = Space.x2)
            .background(if (silent) Midnight.surface2 else Midnight.liveLine, Shapes.m)
            .semantics { contentDescription = shown }
            .padding(Space.x3),
        verticalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        if (call || didntWork) {
            BasicText(
                if (didntWork) t("Didn't work") else t("In a call") + " · " + guard.app,
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.label, fontWeight = FontWeight.Medium),
                modifier = Modifier.background(Midnight.surface3, Shapes.s).padding(horizontal = Space.x3, vertical = Space.x1),
            )
        }
        BasicText(
            if (listening) t("Listening…") else shown,
            style = TextStyle(fontFamily = AppFonts.sans, color = if (silent) Midnight.text else Midnight.liveText, fontSize = Type.bodyL, fontWeight = FontWeight.Medium),
        )
        if (meter && onUnmute != null && guard.db != null) VoiceMeter(guard.db)
        if (silent && !listening) {
            listOf("Is the mic cable in?", "Is the right mic picked in OBS?").forEachIndexed { at, check ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalAlignment = Alignment.CenterVertically) {
                    BasicText("${at + 1}", style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.body, fontWeight = FontWeight.SemiBold))
                    BasicText(t(check), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body))
                }
            }
        }
        if (silent && listening) {
            BasicText(t("Say something. Waiting for OBS to hear your mic."), style = TextRole.muted)
        }
        // Every answer in sight (plan 5.7): the main one full width, the rest in equal halves
        val answers = mutableListOf<Pair<String, () -> Unit>>()
        val main: Pair<String, () -> Unit>? = when {
            onUnmute != null -> (if (unmuting) t("Unmuting…") else if (call) t("Unmute in") + " " + guard.app else t("Unmute")) to {
                if (!unmuting) {
                    unmuting = true
                    onUnmute()
                }
            }
            silent -> t(if (listening) "Checking…" else if (didntWork) "Try again" else "Check again") to {
                if (!listening) {
                    didntWork = false
                    listening = true
                }
            }
            else -> null
        }
        if (onMeantIt != null) answers += t("Keep it muted") to onMeantIt
        if (silent) {
            answers += t("Open mic settings") to onMicSettings!!
            answers += t("I'm quiet on purpose") to guard.onQuiet
        }
        answers += t("Pause 10 min") to onPause
        Column(verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            main?.let { (words, act) -> AlertButton(words, Midnight.accent, act, Modifier.fillMaxWidth()) }
            answers.chunked(2).forEach { pair ->
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    pair.forEach { (words, act) -> AlertButton(words, Midnight.surface3, act, Modifier.weight(1f)) }
                    if (pair.size == 1 && answers.size > 1) Box(Modifier.weight(1f))
                }
            }
        }
    }
}

/** "Your voice right now": a bar and a word, while Mic Guard warns. */
@Composable
internal fun VoiceMeter(db: Float) {
    val word = t(voiceWords(db))
    val heading = t("Your voice right now")
    Column(Modifier.semantics { contentDescription = "$heading: $word" }, verticalArrangement = Arrangement.spacedBy(Space.x1)) {
        Row(Modifier.fillMaxWidth()) {
            BasicText(heading, Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.label))
            BasicText(word, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.label, fontWeight = FontWeight.SemiBold))
        }
        Box(Modifier.fillMaxWidth().heightIn(min = 8.dp).background(Midnight.surface3, RoundedCornerShape(4.dp))) {
            Box(Modifier.fillMaxWidth(voiceFraction(db)).heightIn(min = 8.dp).background(Midnight.liveText, RoundedCornerShape(4.dp)))
        }
        BasicText(t("A sound level only. Nothing is recorded."), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.caption))
    }
}

@Composable
internal fun AlertButton(words: String, background: Color, onClick: () -> Unit, modifier: Modifier = Modifier) {
    BasicText(
        words,
        style = TextStyle(fontFamily = AppFonts.sans, color = if (background == Midnight.accent) Midnight.onAccent else Midnight.text, fontSize = Type.body, fontWeight = FontWeight.SemiBold, textAlign = androidx.compose.ui.text.style.TextAlign.Center),
        modifier = modifier
            .heightIn(min = 44.dp)
            .background(background, Shapes.s)
            .clickable(role = Role.Button) { onClick() }
            .padding(horizontal = Space.x3, vertical = Space.x3),
    )
}

// The stream's health (owner's pick, 16 Dec): the PC judges OBS's own stream status and
// warns when frames drop, the sending speed falls, nothing is sent or OBS is reconnecting.
// The phone shows the PC's words in a slim banner over the top of the keys, and buzzes once.

/** The PC's stream warnings, in the order a person should read them. */
val STREAM_HEALTH = listOf("stream_reconnecting", "stream_speed", "stream_dropped")

/** Whether a warning is the stream's (not Mic Guard's). */
fun isStreamHealth(kind: String): Boolean = kind in STREAM_HEALTH

/** Mic Guard's warnings, as they came. */
fun guardAlerts(alerts: Map<String, String>): Map<String, String> = alerts.filterKeys { !isStreamHealth(it) }

/** The stream's warnings not hidden on this phone, most urgent first. */
fun streamAlerts(alerts: Map<String, String>, hidden: Set<String> = emptySet()): List<Pair<String, String>> =
    STREAM_HEALTH.mapNotNull { kind -> alerts[kind]?.takeIf { kind !in hidden }?.let { kind to it } }

/** A stream warning: the PC's words and Hide. Hidden, it stays away until it clears and comes back. */
@Composable
internal fun HealthBanner(words: String, onHide: (() -> Unit)?) {
    val shown = t(words)
    val said = t("Stream health") + ". " + shown
    Row(
        Modifier
            .fillMaxWidth()
            .padding(top = Space.x2)
            .background(Midnight.surface2, Shapes.m)
            .border(1.dp, Midnight.warnLine, Shapes.m)
            .semantics(mergeDescendants = true) { contentDescription = said; liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Polite }
            .padding(start = Space.x3, top = Space.x2, bottom = Space.x2, end = Space.x2)
            .testTag("stream-health"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        Icon("alert", Midnight.warnText, 20.dp)
        BasicText(shown, modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium))
        if (onHide != null) AlertButton(t("Hide"), Midnight.surface3, onHide)
    }
}

/** The figures a Live panel shows, as (label, words), from the PC's numbers: dashes until OBS says. */
fun liveFigures(numbers: JsonObject?): List<Pair<String, String>> = listOf(
    "On air for" to numberWords("number.live", numbers),
    "Sending" to numberWords("number.speed", numbers),
    "Dropped frames" to numberWords("number.dropped", numbers),
    "OBS's processor" to numberWords("number.cpu", numbers),
)

/** The tablet's Live panel beside the keys: the stream's figures and how it's doing. */
@Composable
internal fun androidx.compose.foundation.layout.ColumnScope.LivePanel(
    state: JsonObject?,
    numbers: JsonObject?,
    alerts: Map<String, String>,
) {
    val live = liveAny(state)
    Column(
        Modifier.weight(1f).padding(top = Space.x3).verticalScroll(rememberScrollState()).testTag("live-panel"),
        verticalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        if (!live) {
            BasicText(t("Not live"), style = TextRole.heading)
            BasicText(t("The stream's figures show here while OBS is live."), style = TextRole.muted)
            return@Column
        }
        val warnings = streamAlerts(alerts)
        BasicText(
            t(if (warnings.isEmpty()) "Stream looks healthy" else "Stream needs a look"),
            style = TextStyle(fontFamily = AppFonts.sans, color = if (warnings.isEmpty()) Midnight.okText else Midnight.warnText, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold),
        )
        for ((_, words) in warnings) {
            Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Icon("alert", Midnight.warnText, 18.dp)
                BasicText(t(words), style = TextRole.muted)
            }
        }
        for ((label, words) in liveFigures(numbers)) {
            Column(
                Modifier.fillMaxWidth().background(Midnight.surface2, Shapes.s).padding(Space.x3)
                    .semantics(mergeDescendants = true) {},
            ) {
                BasicText(t(label), style = TextRole.label)
                BasicText(t(words), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.titleS, fontWeight = FontWeight.SemiBold))
            }
        }
    }
}
