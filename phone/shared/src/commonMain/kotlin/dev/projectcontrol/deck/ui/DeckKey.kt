// One key on the deck, a sound tile, and the words on them.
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
import androidx.compose.ui.semantics.onClick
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
import dev.projectcontrol.deck.model.turned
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

@Composable
internal fun KeyTile(
    tile: Key,
    state: JsonObject?,
    onPress: (Key) -> Unit,
    height: Int = 96,
    numbers: JsonObject? = null,
    waiting: String? = null,
    /** A long press or two taps, with the slot's name: only keys that have one. */
    onSlot: (Key, String) -> Unit = { _, _ -> },
    /** List view (plan 5.21): a key always shows its name there, even an icon-only one. */
    list: Boolean = false,
) {
    // A key that takes turns shows what its next tap runs (plan 9.14)
    val key = turned(tile, state)
    val (words, tone) = if (waiting != null) {
        waiting to when (waiting) {
            "Didn't work" -> Tone.Off
            "Done" -> Tone.Ok
            else -> Tone.Neutral
        }
    } else if (isPcNumber(key.kind) || (isNumberKey(key.kind) && (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected")) {
        numberWords(key.kind, numbers) to Tone.Neutral
    } else {
        keyState(key, state)
    }
    val said = t(if (key.hold) "$words Hold to use".trim() else words)
    // Full effects: a key dips a little while pressed; Light and reduced motion keep it still
    val touch = remember { androidx.compose.foundation.interaction.MutableInteractionSource() }
    var touching by remember { mutableStateOf(false) }
    var about by remember { mutableStateOf(false) }
    LaunchedEffect(about) {
        if (about) {
            kotlinx.coroutines.delay(3500)
            about = false
        }
    }
    // A plain tap on a hold key does nothing, so it says how to use it (plan 5.21)
    var holdTip by remember { mutableStateOf(false) }
    LaunchedEffect(holdTip) {
        if (holdTip) {
            kotlinx.coroutines.delay(2500)
            holdTip = false
        }
    }
    val holdTipWords = t(HOLD_TIP)
    val twoTaps = t("Two taps")
    val useIt = t("Use it")
    val slotSaid = slotWords(key)
    val pressed by touch.collectIsPressedAsState()
    // Feel and sound (final design): the tick and sound as a finger lands, and keys that
    // move only if the person wants them to
    val feel = LocalFeel.current
    LaunchedEffect(pressed || touching) { if (pressed || touching) feel.touched() }
    // A timer key that isn't running (final design): a tap lists 5 to 120 minutes first
    var picking by remember { mutableStateOf(false) }
    val pickTimer = LocalTimerPick.current
    val run: (Key) -> Unit = if (timerToPick(key, state)) ({ picking = true }) else onPress
    if (picking) {
        TimerPicker(key.label, timerStart(timerMinutes(key, state)), { minutes -> pickTimer(key.id, minutes); picking = false }) { picking = false }
    }
    // A bar key (final design): its level as a fill, set by a drag up or down
    val bar = rememberBarDrag(key, state, ::barNow)
    // What a tap does (Edit deck): a sound's bar can mute or unmute in place of − and +
    val speaker = bar.onSpeaker
    val tapRun: (Key) -> Unit = if (key.bar.tapMutes && speaker != null) ({ speaker() }) else run
    // The final design's press: the key travels 4 dp down in 80 ms (none with Light effects)
    val travel by androidx.compose.animation.core.animateFloatAsState(
        if ((pressed || touching) && LocalEffects.current && feel.move) 1f else 0f,
        androidx.compose.animation.core.tween(Final.PRESS),
    )
    // Only keys with another job wait to see a second tap; every other key answers at once
    val slotted = key.longPress != null || key.doubleTap != null
    val talks = key.kind == dev.projectcontrol.deck.model.PUSH_TO_TALK
    val talkStart = if (talks) t("Start talking") else t("Hold the keys down")
    val talkStop = if (talks) t("Stop talking") else t("Let the keys go")
    val press = if (dev.projectcontrol.deck.model.worksWhileHeld(key.kind)) {
        // Down turns the mic on (or holds the shortcut), up mutes it (or lets go); a screen
        // reader gets the two as actions
        Modifier
            .pointerInput(key.id) {
                detectTapGestures(
                    onPress = {
                        touching = true
                        onSlot(key, dev.projectcontrol.deck.model.PTT_DOWN)
                        tryAwaitRelease()
                        touching = false
                        onSlot(key, dev.projectcontrol.deck.model.PTT_UP)
                    },
                )
            }
            .semantics {
                customActions = listOf(
                    androidx.compose.ui.semantics.CustomAccessibilityAction(talkStart) { onSlot(key, dev.projectcontrol.deck.model.PTT_DOWN); true },
                    androidx.compose.ui.semantics.CustomAccessibilityAction(talkStop) { onSlot(key, dev.projectcontrol.deck.model.PTT_UP); true },
                )
            }
    } else if (key.hold || slotted) {
        Modifier
            .pointerInput(key.id, key.longPress, key.doubleTap) {
                detectTapGestures(
                    onPress = { touching = true; tryAwaitRelease(); touching = false },
                    onTap = if (key.hold) ({ holdTip = true }) else ({ tapRun(key) }),
                    onLongPress = when {
                        key.hold -> ({ onPress(key) })
                        key.longPress != null -> ({ onSlot(key, LONG_PRESS) })
                        else -> null
                    },
                    onDoubleTap = if (key.doubleTap != null) ({ onSlot(key, DOUBLE_TAP) }) else null,
                )
            }
            .semantics {
                // TalkBack can't make a pointer gesture: the same jobs as actions it lists
                // (plan 8.29). A hold key's double tap says how to use it, as a tap does;
                // TalkBack's double tap and hold, a deliberate act, runs it
                role = Role.Button
                if (key.hold) {
                    onClick(label = holdTipWords) { holdTip = true; true }
                    onLongClick(label = useIt) { onPress(key); true }
                } else {
                    onClick { tapRun(key); true }
                    if (key.longPress != null) onLongClick(label = key.longPress) { onSlot(key, LONG_PRESS); true }
                }
                if (key.doubleTap != null) {
                    customActions = listOf(
                        androidx.compose.ui.semantics.CustomAccessibilityAction(twoTaps + ": " + key.doubleTap) { onSlot(key, DOUBLE_TAP); true },
                    )
                }
            }
    } else {
        // Press and hold shows what the key does, without running it (plan 5.19)
        Modifier.combinedClickable(
            interactionSource = touch, indication = androidx.compose.foundation.LocalIndication.current, role = Role.Button,
            onLongClickLabel = t("What it does"), onLongClick = { about = true },
        ) { tapRun(key) }
    }
    // The minimal key (plan 4.3 and 4.4): no outline; icon over name, centred; a state is an
    // indicator, not words: on air a red dot and a red frame, on a filled green dot, off a
    // hollow circle (shape and colour, never colour alone). Words come back with Show words,
    // and screen readers hear them always.
    val showWords = LocalShowWords.current
    // A scene key, horizontal or vertical: its name alone, unless you gave it an icon (owner, 11 Dec)
    val scene = (key.kind == "scene" && key.icon == "scene") || (key.kind == "vertical.scene" && key.icon == "vertical")
    val big = isNumberKey(key.kind) && words != "OBS is closed"
    val wordsHere = big || waiting != null || (showWords && said.isNotEmpty())
    // The key style the PC picked (plan 4.5): soft, a gentle fall of the key's colour (or a
    // faint light from the top); solid, one flat tone; outline, a thin edge on the background
    val style = Midnight.keyStyle
    val shape = RoundedCornerShape(Final.radiusKey * Midnight.keyRound)
    // The final design's key (guide board 5): flat; the scene on air is a white key; a tally
    // line along the foot lights red on air and green when the PC confirms it's on
    val white = tone == Tone.Live && scene
    val ink = if (white) Midnight.bg else Midnight.text
    val fill = if (white) SolidColor(Midnight.text) else keyFill(style, keyColour(key.color))
    val frame = when {
        white -> Color.Transparent
        // Light look (plan 5.21): a key's edge reads 3 to 1 on the page, in every style
        Midnight.day -> Midnight.keyEdge
        style == "outline" -> Midnight.line2
        else -> Color.Transparent
    }
    // Under Mic Guard's warning or Levels (plan 5.20): TalkBack skips a key whose middle is
    // covered, as its tap lands there; a key mostly in sight stays
    val coverBottom = LocalCoverBottom.current
    var middle by remember { mutableStateOf(Float.MAX_VALUE) }
    val hidden = middle < coverBottom
    Box(
        Modifier
            .heightIn(min = height.dp)
            .fillMaxWidth()
            .onGloballyPositioned { middle = it.positionInRoot().y + it.size.height / 2f }
            // OBS closed: a key that needs it is dimmed, so it doesn't look ready to press
            .graphicsLayer { translationY = travel * 4.dp.toPx(); alpha = if (words == "OBS is closed") 0.5f else 1f }
            .background(fill, shape)
            .clip(shape)
            .then(bar.modifier)
            .then(timerBar(key, state))
            .border(if (LocalTourRing.current == key.id) 3.dp else 1.dp, if (LocalTourRing.current == key.id) Midnight.accent else frame, shape)
            .then(
                if (hidden) Modifier.clearAndSetSemantics {}
                else Modifier.semantics { contentDescription = listOf(key.label, said, slotSaid).filter { it.isNotEmpty() }.joinToString(", ") },
            )
            .then(press)
            .padding(if (height < 96) 6.dp else 10.dp),
    ) {
        // The state, only when it means something (plan 5.14): the tally line along the foot,
        // red on air and green when on (TalkBack hears the state, and Show words says it);
        // a scene OBS doesn't have, a warning sign top right
        if (!list && (tone == Tone.Live || tone == Tone.Ok)) Box(
            Modifier.align(Alignment.BottomCenter).fillMaxWidth(0.4f).height(if (height < 96) 3.dp else 4.dp)
                .background(if (tone == Tone.Live) Midnight.live else Midnight.ok, CircleShape),
        )
        if (words == dev.projectcontrol.deck.model.SCENE_MISSING) Icon("alert", Midnight.warnText, 16.dp, Modifier.align(Alignment.TopEnd))
        // A bar (final design): step marks every tenth up its side, and a sound's speaker
        // button at its foot, a tap that mutes or unmutes without opening the dial
        if (bar.level != null && bar.marks) Box(
            Modifier.align(Alignment.CenterEnd).fillMaxHeight().width(6.dp).clearAndSetSemantics {}.drawBehind {
                for (step in 1..9) {
                    val y = size.height * step / 10f
                    drawLine(Midnight.text3.copy(alpha = 0.6f), androidx.compose.ui.geometry.Offset(if (step == 5) 0f else size.width / 2, y), androidx.compose.ui.geometry.Offset(size.width, y), strokeWidth = 1.dp.toPx())
                }
            },
        )
        bar.onSpeaker?.let { speaker ->
            val speakerWords = t(if (bar.muted) "Unmute" else "Mute")
            Box(
                Modifier.align(Alignment.BottomStart).size(32.dp).clip(CircleShape)
                    .clickable(role = Role.Button, onClickLabel = speakerWords, onClick = speaker)
                    .semantics { contentDescription = speakerWords },
                contentAlignment = Alignment.Center,
            ) { Icon(if (bar.muted) "soundOff" else "sound", if (bar.muted) Midnight.liveText else Midnight.text2, 18.dp) }
        }
        if (key.hold) Icon("hand", if (white) Midnight.bg else Midnight.text3, 14.dp, Modifier.align(Alignment.TopStart))
        // List view: the icon beside the name, as a list reads, so the name never sits on the
        // line at the foot of a low row
        if (list) Row(
            Modifier.align(Alignment.Center).fillMaxWidth().clearAndSetSemantics {}.padding(horizontal = Space.x4),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.x3),
        ) {
            // A scene has no icon: its place stays, so every name starts at the same edge
            Box(Modifier.size(20.dp)) {
                if (!scene && (key.icon.isNotEmpty() || key.color.isNotEmpty())) Icon(key.icon.ifEmpty { "app" }, if (white) ink else keyColour(key.color) ?: Midnight.text, 20.dp)
            }
            Box(Modifier.weight(1f)) { KeyLabel(key.label, strong = scene, small = height < 96, ink = ink) }
            // A row has room for the state itself: its words, and a dot where a key has its line
            val on = tone == Tone.Live || tone == Tone.Ok
            val rowWords = if (wordsHere) said else if (on) t(words) else ""
            if (rowWords.isNotEmpty()) BasicText(rowWords, maxLines = 1, style = TextStyle(fontFamily = AppFonts.sans, color = if (white) ink else Midnight.text2, fontSize = Type.caption))
            if (on) Box(Modifier.size(8.dp).background(if (tone == Tone.Live) Midnight.live else Midnight.ok, CircleShape))
        } else Column(
            // The key says its name and state itself (saysOnly)
            Modifier.align(Alignment.Center).fillMaxWidth().clearAndSetSemantics {},
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            // Large keys (Look, Key size) carry a larger icon and name, or they'd only be emptier
            val large = height >= LARGE_KEY
            // A key whose icon says it all shows it alone, a size up (plan 5.6)
            val alone = key.iconOnly && key.icon.isNotEmpty() && !showWords && !wordsHere
            // A number key with a long name leaves its icon out: the name's two lines and the
            // number fill the key, which stays as high as the ones beside it
            val drawn = !scene && (key.icon.isNotEmpty() || key.color.isNotEmpty()) && !(big && key.label.length > 14)
            if (drawn) {
                // An app's own logo (plan 7.2) shows bigger than a line icon: it is the whole key
                val logo = alone && key.icon.startsWith("picture:")
                val size = when {
                    logo -> if (height >= 96) 52.dp else 36.dp
                    alone -> if (height >= 96) 36.dp else 26.dp
                    large -> 40.dp
                    else -> if (height >= 96) 28.dp else 20.dp
                }
                Icon(key.icon.ifEmpty { "app" }, if (white) ink else keyColour(key.color) ?: Midnight.text, size)
            }
            // What the icon leaves for the name, so a two-line name keeps the row's height
            // (plan 5.27). With words under it a key may grow instead: nothing is cut there
            val icon = if (drawn) (if (large) 40 else if (height >= 96) 28 else 20) + 8 else 0
            val room = if (wordsHere) null else (height - 2 * (if (height < 96) 6 else 10) - icon).dp
            if (!alone) KeyLabel(key.label, centred = true, strong = scene, small = height < 96, ink = ink, high = room, big = large)
            if (wordsHere) BasicText(
                said, maxLines = 1, overflow = TextOverflow.Ellipsis,
                style = if (big) TextRole.headingS else TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.caption, textAlign = androidx.compose.ui.text.style.TextAlign.Center),
            )
        }
        // Keys change only on the PC (owner, 20 Dec): holding one says what it does and where
        // to change it, and never edits it here
        if (about) TipPopup(keyAbout(key) + "\n" + t(CHANGE_ON_PC))
        if (holdTip) TipPopup(holdTipWords)
    }
}

/** A running countdown's time left from the PC, 0 to 100; null for any other key. */
fun timeLeft(key: Key, state: JsonObject?): Int? =
    ((((state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject)?.get("timeLeft")) as? kotlinx.serialization.json.JsonPrimitive)?.content?.toIntOrNull()

/**
 * A running countdown (final design, "Bar keys: every state"): the time left as a bar
 * that empties, all red once it's over, as the PC's deck draws it.
 */
@Composable
private fun timerBar(key: Key, state: JsonObject?): Modifier {
    val left = timeLeft(key, state) ?: return Modifier
    val accent = Midnight.accent
    val live = Midnight.live
    return Modifier.drawBehind {
        val share = if (left == 0) 1f else left / 100f
        drawRect(
            color = if (left == 0) live.copy(alpha = 0.3f) else accent.copy(alpha = 0.22f),
            topLeft = androidx.compose.ui.geometry.Offset(0f, size.height * (1 - share)),
            size = androidx.compose.ui.geometry.Size(size.width, size.height * share),
        )
    }
}

/** Under what a held key does: decks change on the PC only (owner, 20 Dec). */
const val CHANGE_ON_PC = "Change it on your PC, in Edit deck"

/** What a plain tap on a hold key says (plan 5.21). */
const val HOLD_TIP = "Press and hold this key to use it"

/** A key this tall is a Large one: its icon and name grow with it. */
const val LARGE_KEY = 124

/** A name like "Mic/Aux" stays on one line (plan 5.21): no break after a slash. */
fun keepTogether(label: String): String = label.replace("/", "/\u2060")

/** Whether a name fits its key at one size: each word on one line, and all of it in two. */
data class LabelFit(val word: Boolean, val whole: Boolean)

/**
 * The size a key's name is drawn at, and whether it is shown on two lines (else one, ending
 * in "…"). Each size is measured, never worked out from another: Android grows large text by
 * its own curve, and a size worked out by proportion broke "Gameplay" into "Gamepla y"
 * (hand test, 23 Dec). A word never breaks inside: below [least] only one long word goes
 * smaller, down to [wordLeast].
 */
fun fitLabel(label: String, base: Float, least: Float, wordLeast: Float, fits: (String, Float) -> LabelFit): Pair<Float, Boolean> {
    val words = keepTogether(label)
    var size = base
    while (size >= least) {
        val now = fits(words, size)
        if (now.word && now.whole) return size to true
        size -= 0.5f
    }
    if (!fits(words, least).word) while (size >= wordLeast) {
        val now = fits(words, size)
        if (now.word && now.whole) return size to true
        size -= 0.5f
    }
    // Too long even so: two lines if no word breaks, else one, ending in "…"
    return least to fits(words, least).word
}

/** Only dashes, lines and spaces, with at least two dashes: a divider (plan 5.15). */
fun isDividerLabel(label: String): Boolean =
    label.count { it == '-' || it == '—' || it == '–' || it == '_' || it == '=' } >= 2 &&
        label.all { it == '-' || it == '—' || it == '–' || it == '_' || it == '=' || it.isWhitespace() }

/** What a key does, in plain words, for a long press (plan 5.19). Never runs it. */
fun keyAbout(key: Key): String = when {
    key.kind == "scene" && key.scene != null -> "Switches to " + key.scene
    key.kind == "vertical.scene" && key.vscene != null -> "Switches the vertical stream to " + key.vscene
    key.kind == "group" -> "Opens " + key.label + ": " + key.pages.sumOf { it.keys.size } + " keys"
    key.kind == "steps" && key.steps == 1 -> "Runs 1 step"
    key.kind == "steps" -> "Runs " + key.steps + " steps, one after another"
    key.kind.startsWith("mute") && key.source != null -> "Mutes or unmutes " + key.source
    key.kind == "none" -> "Does nothing yet: set it up on the PC"
    else -> key.label + (if (key.needsObs) " (in OBS)" else "")
}

/** A key's face in the style the PC picked; sound keys wear it too (plan 6.43). Flat, as
 *  the final design draws every key: a key's own colour shows on its icon; solid keys keep
 *  a calm wash of it. */
internal fun keyFill(style: String, own: Color?): Brush = when (style) {
    "outline" -> SolidColor(Color.Transparent)
    "solid" -> SolidColor(if (own != null) lerp(Midnight.surface2, own, 0.22f) else Midnight.surface2)
    else -> SolidColor(Midnight.surface2)
}


@Composable
internal fun SoundTile(name: String, status: String?, height: Int, onPlay: () -> Unit) {
    // A sound key looks like a scene key (owner, 11 Dec): the same square, face and name;
    // playing, a filled green dot top right, as an on key (never colour alone: TalkBack and
    // the words under the name say it)
    val said = listOfNotNull("Play $name", status?.let { t(it) }).joinToString(", ")
    val style = Midnight.keyStyle
    val shape = RoundedCornerShape(Final.radiusKey * Midnight.keyRound)
    Box(
        Modifier
            .heightIn(min = height.dp)
            .fillMaxWidth()
            .background(keyFill(style, null), shape)
            // A ring round the key while its sound plays (plan 5.17), with the dot and Playing
            .border(if (status == "Playing") 2.dp else 1.dp, if (status == "Playing") Midnight.ok else if (style == "outline") Midnight.line2 else Color.Transparent, shape)
            .clickable(role = Role.Button, onClick = onPlay)
            .saysOnly(said)
            .padding(if (height < 96) 6.dp else 10.dp),
    ) {
        if (status == "Playing") Box(Modifier.align(Alignment.TopEnd).size(10.dp).background(Midnight.ok, CircleShape))
        Column(
            Modifier.align(Alignment.Center).fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            KeyLabel(name, centred = true, strong = true, small = height < 96)
            if (status != null) BasicText(
                t(status), maxLines = 1,
                style = TextStyle(fontFamily = AppFonts.sans, color = if (status == "Playing") Midnight.okText else Midnight.text2, fontSize = Type.caption, textAlign = TextAlign.Center),
            )
        }
    }
}

/** The board's sound OBS says is playing: its id and name. */
fun nowPlaying(state: JsonObject?): Pair<String, String>? {
    val sound = state?.get("nowPlaying") as? JsonObject ?: return null
    val id = (sound["id"] as? JsonPrimitive)?.contentOrNull ?: return null
    return id to (sound["name"] as? JsonPrimitive)?.contentOrNull.orEmpty()
}

/** What a sound's tile says: Playing only once OBS confirms; Starting… after a tap. */
fun soundStatus(id: String, playingId: String?, startingId: String?): String? = when (id) {
    playingId -> "Playing"
    startingId -> "Starting…"
    else -> null
}

/** A key's other jobs, for TalkBack: "Long press: Break, Two taps: Clip". */
@Composable
internal fun slotWords(key: Key): String = listOfNotNull(
    key.longPress?.let { t("Long press") + ": " + it },
    key.doubleTap?.let { t("Two taps") + ": " + it },
    key.shift?.let { t("Shift") + ": " + it },
).joinToString(", ")

/**
 * A key's label: 16 sp, two lines at most. A word too long for the key ("Gameplay" on a
 * narrow phone) makes the label smaller, down to 11 sp, rather than break inside the word.
 */
@Composable
internal fun KeyLabel(label: String, centred: Boolean = false, strong: Boolean = false, small: Boolean = false, ink: Color = Midnight.text, high: androidx.compose.ui.unit.Dp? = null, big: Boolean = false) {
    // Small keys (the phone's default, owner 10 December 2026) start at 13 sp and may go to
    // 12, never smaller (plan 6.48): Material 3's smallest reading size is 11 sp, and a key
    // is read at arm's length while live. A longer name ends in "…" and TalkBack says it whole
    // A label of only dashes is a divider (plan 5.15), drawn as a line, not "------…"
    if (isDividerLabel(label)) {
        Box(Modifier.fillMaxWidth(0.6f).height(2.dp).background(Midnight.line2, CircleShape))
        return
    }
    val base = if (small) 13f else if (big) 20f else 16f
    // With Android's largest text a name shrinks before it is cut (plan 5.27), and never
    // under the size it has at the usual text size: "Starting soon" whole at 14 dp reads
    // better than "Start…" at 26
    val scale = androidx.compose.ui.platform.LocalDensity.current.fontScale
    // (At a larger text a small key may go to 11 dp, Material 3's smallest, before a cut)
    val least = if (small) (if (scale > 1f) 11f / scale else 12f) else minOf(13f, 14f / scale)
    // One long word may go a little smaller still, before it is cut
    val wordLeast = minOf(least, 11f / scale)
    androidx.compose.foundation.layout.BoxWithConstraints(contentAlignment = if (centred) Alignment.Center else Alignment.TopStart) {
        val measurer = androidx.compose.ui.text.rememberTextMeasurer()
        val style = TextStyle(fontFamily = AppFonts.sans,
            color = ink,
            fontSize = base.sp,
            fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Medium,
            textAlign = if (centred) androidx.compose.ui.text.style.TextAlign.Center else androidx.compose.ui.text.style.TextAlign.Start,
        )
        val room = constraints.maxWidth
        val tall = high?.let { with(androidx.compose.ui.platform.LocalDensity.current) { it.roundToPx() } }
        val (size, fits) = remember(label, room, tall, scale) {
            fitLabel(label, base, least, wordLeast) { words, at ->
                val name = measurer.measure(
                    words, style.copy(fontSize = at.sp), maxLines = 2,
                    constraints = androidx.compose.ui.unit.Constraints(maxWidth = room),
                )
                LabelFit(
                    word = name.multiParagraph.intrinsics.minIntrinsicWidth <= room,
                    whole = !name.didOverflowHeight && (tall == null || name.size.height <= tall),
                )
            }
        }
        // Still too long at the least size: one line ending in "…", never a word cut in two
        BasicText(
            keepTogether(label),
            maxLines = if (fits) 2 else 1,
            softWrap = fits,
            overflow = TextOverflow.Ellipsis,
            style = style.copy(fontSize = size.sp),
        )
    }
}


/** Under the Sounds page: Test mode, and what's playing. */
@Composable
internal fun SoundsFooter(
    state: JsonObject?,
    sounds: kotlin.collections.List<BoardSound>,
    playing: Pair<String, String>?,
    onSoundTest: (Boolean) -> Unit,
    onStopSound: () -> Unit,
    onVolume: (String, Int) -> Unit = { _, _ -> },
) {
    // The board's level: every sound at once, as the PC's Sounds page sets it
    if (sounds.isNotEmpty()) soundsLevel(state)?.let { LevelRow(it.copy(name = t(it.name)), onVolume, { _, _ -> }, step = 5) }
    val soundTest = soundTestOn(state)
    if (soundTest) {
        Row(
            Modifier.fillMaxWidth().padding(top = Space.x2).background(Midnight.surface2, Shapes.m).padding(horizontal = Space.x3, vertical = Space.x2),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicText(t("Test mode: only you hear sounds"), modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body))
            Chip("Turn off", false) { onSoundTest(false) }
        }
    } else if (sounds.isNotEmpty()) {
        Row(Modifier.padding(top = Space.x2)) { Chip("Test mode", false) { onSoundTest(true) } }
    }
    if (playing != null) {
        Row(Modifier.padding(vertical = Space.x2), verticalAlignment = Alignment.CenterVertically) {
            BasicText(t("Now playing") + ": " + playing.second, modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.okText, fontSize = Type.bodyL))
            Chip("Stop all", false, onClick = onStopSound)
        }
    }
}
