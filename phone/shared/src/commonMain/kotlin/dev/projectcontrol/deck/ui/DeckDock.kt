// The dock: the bar at the bottom (a rail on its side), its keys and tools, and how they fit.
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

/** Test mode, as the PC says: never from the phone's own tap. */
fun soundTestOn(state: JsonObject?): Boolean = (state?.get("soundTest") as? JsonPrimitive)?.booleanOrNull == true

/** The bar's buttons, Panic last; with Panic on the left, the same buttons mirrored. */
fun <T> barOrder(buttons: kotlin.collections.List<T>, panicLeft: Boolean): kotlin.collections.List<T> =
    if (panicLeft) buttons.reversed() else buttons

/** The deck's "Type text" keys, every page, for the tablet's Snippets list. */
fun snippetKeys(deck: Deck): kotlin.collections.List<Key> =
    deck.pages.flatMap { it.keys }.filter { it.kind == "text" }.distinctBy { it.id }

/** The deck's call keys (Teams, Zoom, Meet), every page, beside the tablet's keys. */
fun callKeys(deck: Deck): kotlin.collections.List<Key> =
    deck.pages.flatMap { it.keys }
        .filter { key -> listOf("teams.", "zoom.", "meet.").any { key.kind.startsWith(it) } }
        .distinctBy { it.id }

/** What sits beside the keys on a wide tablet. */
enum class SidePanel { Live, Chat, Work }

/** The panel a wide tablet opens on: chat when the deck has it, else Live while Streaming is on, else Work. */
fun firstPanel(hasChat: Boolean, streaming: Boolean): SidePanel = when {
    hasChat -> SidePanel.Chat
    streaming -> SidePanel.Live
    else -> SidePanel.Work
}

const val SIDE_PANEL_WIDTH = 300

/** A tablet 900 wide or more has room for a panel beside the keys. */
fun hasSidePanel(width: Int): Boolean = width >= 900

/** Tablets: 5 columns from 600 wide, 6 (beside the panel) from 900, at Medium, and one fewer at Large; Small and List keep their own. */
fun tabletColumns(width: Int, size: KeySize): Int? {
    val medium = when {
        size != KeySize.Large && size != KeySize.Medium -> return null
        width >= 900 -> 6
        width >= 600 -> 5
        else -> return null
    }
    return if (size == KeySize.Large) medium - 1 else medium
}

/** A tablet: its short side is 600 dp or more, whichever way it's held. */
fun isTablet(width: Int, height: Int): Boolean = minOf(width, height) >= 600

/** Where this screen counts for Show on: "tablet" on a tablet, else "phone". */
fun screenPlace(width: Int, height: Int): String = if (isTablet(width, height)) "tablet" else "phone"

/** Keys across on its side (owner, 11 Dec): six square keys share the width at Medium;
 *  Large is one fewer, and Small eight while each keeps 56 dp (hand test, 23 Dec: every
 *  size looked the same). */
fun sideColumns(width: Int, size: KeySize): Int = when (size) {
    KeySize.Large -> 5
    KeySize.Small -> if (sideKey(width, 8) > 56) 8 else 6
    else -> 6
}

/** On its side: `across` square keys share the width, never under 56 dp. */
fun sideKey(width: Int, across: Int = 6): Int = maxOf(56, (width - (across - 1) * KEY_GAP) / across)

/**
 * A phone upright (plan 5.6): two keys across at Large, three at Medium, two only when three
 * would be narrower than 96 dp; four at Small (three under 56 dp); List keeps its rows. `width` is inside the margins.
 */
fun phoneColumns(width: Int, size: KeySize): Int? = when {
    width >= 600 || size == KeySize.List -> null
    size == KeySize.Small -> if ((width - 3 * KEY_GAP) / 4 >= 56) 4 else 3
    size == KeySize.Large -> 2
    (width - 2 * KEY_GAP) / 3 >= 96 -> 3
    else -> 2
}

/** On its side: wider than tall, and short enough that the bar would eat the keys. */
fun onItsSide(width: Int, height: Int): Boolean = width > height && height < 600

/** Each dock tool's name in Look. */
val DOCK_TOOL_WORDS = mapOf(
    "sounds" to "Sounds", "chat" to "Chat", "preview" to "Preview",
    "plan" to "Plan", "focus" to "Focus", "levels" to "Levels", "stats" to "Stats", "lock" to "Lock the deck",
)

/** One of the dock's buttons: its share, and how to draw it at a size. */
internal typealias DockButton = Pair<Float, @Composable (Modifier) -> Unit>

/** A tool in the dock (plan 5.8): its icon, its name for screen readers, open or not. */
class DockTool(val icon: String, val words: String, val open: Boolean, val onClick: () -> Unit)

/**
 * What fits in the dock along `room` dp (plan 5.8): every button at least 44 dp with 8 dp
 * between and 8 dp of tray each end. The mic, Undo and Panic always stay; when there are more
 * buttons than fit, the dock's tools go first, from the end, then the pinned keys.
 * Returns how many pins and tools to keep.
 */
fun dockFit(room: Int, always: Int, pins: Int, tools: Int): Pair<Int, Int> {
    val fits = maxOf(always, (room - 16 + 8) / (44 + 8))
    var keepTools = tools
    var keepPins = pins
    while (always + keepPins + keepTools > fits && keepTools > 0) keepTools--
    while (always + keepPins + keepTools > fits && keepPins > 0) keepPins--
    return keepPins to keepTools
}

/**
 * The dock's square, so every button fits along `room` (its width upright, its height on its
 * side): the usual size when there is room, smaller with more buttons, never under 44 dp.
 */
fun dockSquare(room: Int, buttons: Int, usual: Int): Int =
    if (buttons <= 0) usual else ((room - 16 - 8 * (buttons - 1)) / buttons).coerceIn(44, usual)

/** A dock button's length along the dock: `places` squares and the gaps between them (Panic: 2). */
fun dockLength(square: androidx.compose.ui.unit.Dp, places: Float): androidx.compose.ui.unit.Dp =
    square * places + Space.x2 * (places - 1f)

/** The bar: the mic, up to two pinned keys, the dock's tools, Undo after Panic, and Panic always at the end. */
@Composable
internal fun BottomBar(
    deck: Deck,
    state: JsonObject?,
    canUndo: Boolean,
    onPress: (Key) -> Unit,
    onMic: () -> Unit,
    onUndo: () -> Unit,
    onPanic: () -> Unit,
    rail: Boolean,
    panicLeft: Boolean = false,
    pins: List<Key> = deck.bar.take(2),
    tools: List<DockTool> = emptyList(),
    /** What the buttons show, and what Panic shows (Settings › Dock). */
    face: Face = Face.Icon,
    panicFace: Face = Face.Both,
    /** A pinned key's other jobs: push to talk's down and up, a long press, two taps. */
    onSlot: (Key, String) -> Unit = { _, _ -> },
) {
    val connected = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
    val micName = (state?.get("micName") as? JsonPrimitive)?.contentOrNull
    val micMuted = (state?.get("mic") as? JsonPrimitive)?.contentOrNull == "muted"
    // The buttons in four groups: the mic, your pins, the dock's tools, then Undo and Panic.
    // Panic is last, so always at the end (bottom right on its side), or first when the
    // person chose the left. What doesn't fit leaves the dock (dockFit), never Panic.
    val head = buildList<DockButton> {
        if (connected && micName != null) {
            val said = t(if (micMuted) "Mic muted" else "Mic on")
            add(1f to { m -> BarButton(said, if (micMuted) "micOff" else "mic", if (micMuted) Midnight.liveLine else Midnight.surface2, Midnight.text, m, onMic, face = face) })
        }
    }
    val pinned = pins.map { turned(it, state) }.map { key ->
        val (words, _) = keyState(key, state)
        val said = listOf(key.label, t(words)).filter { it.isNotEmpty() }.joinToString(", ")
        val gestures = pinGestures(key, onPress, onSlot)
        1f to @Composable { m: Modifier -> BarButton(key.label, key.icon.ifEmpty { "app" }, Midnight.surface2, keyColour(key.color) ?: Midnight.text, m, { onPress(key) }, said, face, gestures) }
    }
    val toolButtons = tools.map { tool ->
        val said = tool.words + if (tool.open) ", " + t("open") else ""
        1f to @Composable { m: Modifier -> BarButton(tool.words, tool.icon, if (tool.open) Midnight.surface3 else Midnight.surface2, Midnight.text, m, tool.onClick, said, face) }
    }
    val tail = buildList<DockButton> {
        if (canUndo) add(1f to { m -> BarButton(t("Undo"), "undo", Midnight.surface3, Midnight.text, m, onUndo, t("Undo Panic"), face) })
        if (deck.hasPanic) {
            add(2f to { m -> BarButton(t("Panic"), "eyeOff", Midnight.panic, Color.White, m, onPanic, t("Panic: hide the stream"), panicFace) })
        }
    }
    if (head.size + pinned.size + toolButtons.size + tail.size == 0) return
    fun fitting(room: Int): List<DockButton> {
        // Panic takes two places (owner, 12 Dec), so it counts twice
        val always = (head + tail).sumOf { it.first.toInt() }
        val (keepPins, keepTools) = dockFit(room, always, pinned.size, toolButtons.size)
        return barOrder(head + pinned.take(keepPins) + toolButtons.take(keepTools) + tail, panicLeft && !rail)
    }
    // The dock (owner, 10 December 2026): the mic, your pins and your tools as equal squares in
    // one rounded tray, centred under the keys (on its side, at the bottom of the right edge),
    // so the keys get the room. Panic is two squares long (owner, 12 Dec): twice as easy to hit,
    // and it stands out by its size, its red, its icon and its place at the end.
    val usual = if (face == Face.Icon) 52 else 64
    val tray = Modifier.background(Midnight.surface1, Shapes.l).padding(Space.x2)
    if (rail) {
        androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxHeight(), contentAlignment = Alignment.BottomCenter) {
            val room = maxHeight.value.toInt()
            val buttons = fitting(room)
            val square = dockSquare(room, buttons.sumOf { it.first.toInt() }, usual).dp
            Column(tray, verticalArrangement = Arrangement.spacedBy(Space.x2)) {
                buttons.forEach { (places, button) -> button(Modifier.size(width = square, height = dockLength(square, places))) }
            }
        }
    } else {
        androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxWidth().padding(top = Space.x2, bottom = Space.x1), contentAlignment = Alignment.Center) {
            val room = maxWidth.value.toInt()
            val buttons = fitting(room)
            val square = dockSquare(room, buttons.sumOf { it.first.toInt() }, usual).dp
            Row(tray, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                buttons.forEach { (places, button) -> button(Modifier.size(width = dockLength(square, places), height = square)) }
            }
        }
    }
}

@Composable
internal fun BarButton(
    words: String,
    icon: String,
    back: Color,
    front: Color,
    modifier: Modifier,
    onClick: () -> Unit,
    said: String = words,
    face: Face = Face.Icon,
    /** A pinned key's own gestures, in place of a tap (see [pinGestures]). */
    gestures: Modifier? = null,
) {
    // A long press shows its name for a moment (plan 5.21), as the deck's tool row does
    var tip by remember { mutableStateOf(false) }
    LaunchedEffect(tip) {
        if (tip) {
            kotlinx.coroutines.delay(1500)
            tip = false
        }
    }
    androidx.compose.foundation.layout.BoxWithConstraints(
        modifier
            .background(back, nested(Radius.l, Space.x2))
            .then(gestures ?: Modifier.combinedClickable(role = Role.Button, onLongClick = { tip = true }, onClick = onClick))
            .semantics { contentDescription = said }
            .padding(horizontal = if (face == Face.Icon) Space.x2 else Space.x1, vertical = Space.x1),
        contentAlignment = Alignment.Center,
    ) {
        // Panic lying along the dock is long enough for its word beside its icon
        val along = maxWidth > maxHeight * 1.5f
        val high = maxHeight
        when {
            face == Face.Icon -> Icon(icon, front, 24.dp)
            face == Face.Words -> KeyLabel(words, centred = true, strong = true, small = true, ink = front, high = high)
            along -> Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Icon(icon, front, 20.dp)
                KeyLabel(words, strong = true, small = true, ink = front, high = high)
            }
            else -> Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Icon(icon, front, 20.dp)
                KeyLabel(words, centred = true, strong = true, small = true, ink = front, high = high - 20.dp)
            }
        }
        if (tip) TipPopup(words)
    }
}

/**
 * A pinned key works in the dock as it does on the deck (owner, 15 Dec): push to talk is on
 * while held, and a long press or two taps run the key's other jobs. Null for a key that
 * only taps, which keeps the dock's own long press (its name, for a moment).
 */
@Composable
internal fun pinGestures(key: Key, onPress: (Key) -> Unit, onSlot: (Key, String) -> Unit): Modifier? {
    val talks = key.kind == dev.projectcontrol.deck.model.PUSH_TO_TALK
    val talkStart = if (talks) t("Start talking") else t("Hold the keys down")
    val talkStop = if (talks) t("Stop talking") else t("Let the keys go")
    val twoTaps = t("Two taps")
    return when {
    dev.projectcontrol.deck.model.worksWhileHeld(key.kind) ->
        Modifier
            .pointerInput(key.id) {
                detectTapGestures(
                    onPress = {
                        onSlot(key, dev.projectcontrol.deck.model.PTT_DOWN)
                        tryAwaitRelease()
                        onSlot(key, dev.projectcontrol.deck.model.PTT_UP)
                    },
                )
            }
            .semantics {
                role = Role.Button
                customActions = listOf(
                    androidx.compose.ui.semantics.CustomAccessibilityAction(talkStart) { onSlot(key, dev.projectcontrol.deck.model.PTT_DOWN); true },
                    androidx.compose.ui.semantics.CustomAccessibilityAction(talkStop) { onSlot(key, dev.projectcontrol.deck.model.PTT_UP); true },
                )
            }
    key.longPress != null || key.doubleTap != null ->
        Modifier
            .pointerInput(key.id, key.longPress, key.doubleTap) {
                detectTapGestures(
                    onTap = { onPress(key) },
                    onLongPress = if (key.longPress != null) ({ onSlot(key, LONG_PRESS) }) else null,
                    onDoubleTap = if (key.doubleTap != null) ({ onSlot(key, DOUBLE_TAP) }) else null,
                )
            }
            .semantics {
                role = Role.Button
                onClick { onPress(key); true }
                key.longPress?.let { words -> onLongClick(label = words) { onSlot(key, LONG_PRESS); true } }
                key.doubleTap?.let { words ->
                    customActions = listOf(androidx.compose.ui.semantics.CustomAccessibilityAction("$twoTaps: $words") { onSlot(key, DOUBLE_TAP); true })
                }
            }
    else -> null
    }
}

/** The tablet's Work panel beside the keys: the call and its notes, Focus, the desk sign, call keys and snippets. */
@Composable
internal fun androidx.compose.foundation.layout.ColumnScope.WorkPanel(
    deck: Deck,
    state: JsonObject?,
    focus: FocusRun?,
    clock: Long,
    focusAsk: Boolean,
    onFocus: (Int) -> Unit,
    onFocusBreak: () -> Unit,
    onFocusStop: () -> Unit,
    signFollows: Boolean,
    onSignFollows: (Boolean) -> Unit,
    onPutUpSign: (String) -> Unit,
    press: (Key) -> Unit,
) {
    NextCallCard(state) // the next call on the PC's calendar, when there is one
    CallCard(state) // the call open on the PC, Mic and camera, call notes
    FocusPage(focus, clock, focusAsk, onFocus, onFocusBreak, onFocusStop, Modifier.weight(1f).padding(top = Space.x2), signFollows, onSignFollows)
    BasicText(t("Desk sign") + " · " + t("on your desk sign phone"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
    Row(Modifier.padding(top = Space.x1).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
        DESK_SIGNS.forEach { sign -> Chip(sign, false) { onPutUpSign(sign) } }
    }
    val calls = callKeys(deck)
    val useIt = t("Use it")
    if (calls.isNotEmpty()) {
        BasicText(t("Call keys"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
        Row(Modifier.padding(top = Space.x1).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            calls.forEach { key ->
                BasicText(
                    if (key.hold) key.label + " · " + t("Hold to use") else key.label,
                    style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
                    modifier = Modifier.heightIn(min = 48.dp)
                        .background(Midnight.surface2, nested(Radius.l, Space.x3))
                        .then(
                            if (key.hold) {
                                // TalkBack's double tap and hold runs it, as a hold does (plan 8.29)
                                Modifier.pointerInput(key.id) { detectTapGestures(onLongPress = { press(key) }) }
                                    .semantics { role = Role.Button; onLongClick(label = useIt) { press(key); true } }
                            }
                            else Modifier.clickable(role = Role.Button) { press(key) },
                        )
                        .padding(horizontal = Space.x3, vertical = Space.x4),
                )
            }
        }
    }
    val snippets = snippetKeys(deck)
    if (snippets.isNotEmpty()) {
        BasicText(t("Snippets") + " · " + t("Tap to type it on the PC"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
        Column(Modifier.padding(top = Space.x1).heightIn(max = 240.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            snippets.forEach { key ->
                BasicText(
                    key.label,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    style = TextRole.bodyL,
                    modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                        .background(Midnight.surface2, nested(Radius.l, Space.x3))
                        .clickable(role = Role.Button) { press(key) }
                        .padding(horizontal = Space.x3, vertical = Space.x4),
                )
            }
        }
    } else {
        // None yet (final design, Tablet: Work): how to make one, on the PC, where decks change
        BasicText(t("Snippets"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
        BasicText(t("No snippets yet. Make one on your PC: Edit deck, then This PC, then Type a text snippet."), style = TextRole.muted)
    }
}
