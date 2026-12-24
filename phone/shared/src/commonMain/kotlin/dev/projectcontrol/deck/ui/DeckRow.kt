// The deck's one row: tool and deck chips, page tabs and dots, and the bottom sheet.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.platform.LocalDensity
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
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.scrollBy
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
import androidx.compose.runtime.mutableLongStateOf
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
import androidx.compose.ui.semantics.paneTitle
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

/** A tool in the one row: its icon with its name under it (hand test, 23 Dec); chosen is a fill and an edge. */
@Composable
internal fun ToolChip(icon: String, words: String, chosen: Boolean, onClick: () -> Unit) {
    val said = t(words)
    Column(
        Modifier
            .markChosen(chosen)
            .heightIn(min = ROW_CHIP)
            .widthIn(min = 56.dp)
            .background(if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .then(if (chosen) Modifier.border(1.dp, Midnight.line2, Shapes.s) else Modifier)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = said; if (chosen) selected = true }
            .padding(horizontal = Space.x2, vertical = Space.x1),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        val ink = if (chosen) Midnight.text else Midnight.text2
        Icon(icon, ink, 20.dp)
        BasicText(said, maxLines = 1, modifier = Modifier.clearAndSetSemantics {}, style = TextStyle(fontFamily = AppFonts.sans, color = ink, fontSize = Type.caption, fontWeight = FontWeight.Medium))
    }
}

/** Every chip in the one row is this tall, so tools, pages and decks line up. */
private val ROW_CHIP = 48.dp

/** Where the chosen chip is, so a row wider than the screen can bring it into sight. */
internal class RowSpot { var chip: androidx.compose.ui.layout.LayoutCoordinates? = null }

private val LocalRowSpot = compositionLocalOf<RowSpot?> { null }

@Composable
private fun Modifier.markChosen(chosen: Boolean): Modifier {
    val spot = LocalRowSpot.current ?: return this
    return if (chosen) onGloballyPositioned { spot.chip = it } else this
}

/** How far to scroll a chip `width` long that starts at `x`: 0 when it shows whole, clear of
 *  the faded `edge`. Otherwise it comes to the start of `view`, in line with the keys, so no
 *  half of another chip stands before it. */
fun intoView(x: Float, width: Float, view: Float, edge: Float): Float = if (x >= 0 && x + width <= view - edge) 0f else x

/** A deck in the one row: its name, with a small deck mark so it reads apart from the pages.
 *  Not a chip the row moves to (markChosen): that is the page you're on. */
@Composable
internal fun DeckChip(name: String, chosen: Boolean, icon: String = "", onClick: () -> Unit) {
    Row(
        Modifier
            .heightIn(min = ROW_CHIP)
            .background(if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .then(if (chosen) Modifier.border(1.dp, Midnight.line2, Shapes.s) else Modifier)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { selected = chosen }
            .padding(horizontal = Space.x4, vertical = Space.x3),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        // Its own icon from the PC (plan 6.30) when the phone knows it, else the deck icon
        Icon(if (icon in ICONS) icon else "grid", if (chosen) Midnight.text else Midnight.text2, 18.dp)
        BasicText(name, maxLines = 1, style = TextStyle(fontFamily = AppFonts.sans, color = if (chosen) Midnight.text else Midnight.text2, fontSize = Type.body, fontWeight = if (chosen) FontWeight.Medium else FontWeight.Normal))
    }
}

/** The page a sideways swipe of `moved` dp leads to: 48 dp or more turns one page, never past the ends. */
fun turnPage(page: Int, pages: Int, moved: Float): Int = when {
    pages <= 1 -> 0
    // The pages loop (owner, 12 Dec): past the last comes the first, and back again
    moved <= -48f -> (page + 1) % pages
    moved >= 48f -> (page - 1 + pages) % pages
    else -> page
}

/** The most dots shown at once; with more pages they move with you, looping round. */
const val MOST_DOTS = 7

/**
 * Which pages' dots show: all of them, or with more than [MOST_DOTS] the ones round this
 * page, looping round the ends, this page in the middle.
 */
fun dotWindow(current: Int, count: Int): List<Int> =
    if (count <= MOST_DOTS) (0 until count).toList()
    else (-(MOST_DOTS / 2)..(MOST_DOTS / 2)).map { ((current + it) % count + count) % count }

/**
 * Page dots (plan 5.10): a long filled mark for this page, rings for the others (shape, not
 * colour alone). Each dot is a 44 dp target that opens its page, a swipe across them turns
 * the page too, and the page's name shows for a moment when it changes.
 */
@Composable
internal fun PageDots(names: List<String>, current: Int, onPick: (Int) -> Unit) {
    val count = names.size
    val said = "${t("Page")} ${current + 1} / $count"
    var flash by remember { mutableStateOf<String?>(null) }
    var first by remember { mutableStateOf(true) }
    LaunchedEffect(current) {
        if (first) { first = false; return@LaunchedEffect }
        flash = names.getOrNull(current)
        kotlinx.coroutines.delay(1200)
        flash = null
    }
    val density = androidx.compose.ui.platform.LocalDensity.current.density
    // The page's name shows for a moment over the keys, above the dots: it takes no room
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        val name = flash
        if (name != null) {
            BasicText(
                name,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .offset(y = (-30).dp)
                    .background(Midnight.surface3, CircleShape)
                    .padding(horizontal = Space.x3, vertical = Space.x1),
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.label, fontWeight = FontWeight.SemiBold),
            )
        }
        Row(
            Modifier
                // One stop for a screen reader, not one a dot: the row above has a tab for each page
                .saysOnly(said)
                .pointerInput(count, current) {
                    var moved = 0f
                    detectHorizontalDragGestures(
                        onDragStart = { moved = 0f },
                        onDragEnd = { onPick(turnPage(current, count, moved / density)) },
                    ) { _, amount -> moved += amount }
                },
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val shown = dotWindow(current, count)
            shown.forEachIndexed { at, i ->
                // With more pages than dots, the end dots are smaller: there are more beyond
                val edge = count > MOST_DOTS && (at == 0 || at == shown.lastIndex)
                Box(
                    Modifier
                        .size(if (count > MOST_DOTS) 36.dp else 44.dp, 44.dp)
                        .semantics { contentDescription = names[i] }
                        .clickable(role = Role.Tab) { onPick(i) },
                    contentAlignment = Alignment.Center,
                ) {
                    if (i == current) Box(Modifier.size(width = 24.dp, height = 10.dp).background(Midnight.text, CircleShape))
                    else Box(Modifier.size(if (edge) 6.dp else 10.dp).border(1.5.dp, Midnight.text2, CircleShape))
                }
            }
        }
    }
}

/**
 * The one row (plan 5.1): when it's wider than the screen it loops round, so the end leads
 * back to the start in either direction; when it fits it sits still and shows once. The
 * copies on either side are hidden from screen readers, which hear every chip once.
 */
@Composable
internal fun LoopRow(modifier: Modifier, chosen: Any? = null, content: @Composable () -> Unit) {
    val gap = 8.dp
    androidx.compose.ui.layout.SubcomposeLayout(modifier) { constraints ->
        val once = subcompose("measure") {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
        }.map { it.measure(constraints.copy(minWidth = 0, maxWidth = androidx.compose.ui.unit.Constraints.Infinity)) }
        val wide = once.maxOfOrNull { it.width } ?: 0
        val loops = wide > constraints.maxWidth
        val shown = subcompose("shown") {
            if (!loops) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
            } else {
                val lap = wide + gap.roundToPx()
                val scroll = rememberScrollState(lap)
                // Keep to the middle copy: a lap either way lands on the same chips. A row that
                // grows (OBS's tools join it as the PC answers) keeps showing the chips it did
                val before = remember { intArrayOf(lap) }
                LaunchedEffect(lap) {
                    if (before[0] != lap) {
                        androidx.compose.runtime.withFrameNanos { }
                        scroll.dispatchRawDelta((lap - before[0]).toFloat())
                        before[0] = lap
                    }
                    androidx.compose.runtime.snapshotFlow { scroll.value }.collect { at ->
                        if (at < lap / 2) scroll.dispatchRawDelta(lap.toFloat())
                        else if (at > lap * 3 / 2) scroll.dispatchRawDelta(-lap.toFloat())
                    }
                }
                // The chosen chip comes into sight when it changes, and when the row itself does
                val spot = remember { RowSpot() }
                var view by remember { mutableStateOf<androidx.compose.ui.layout.LayoutCoordinates?>(null) }
                val moving = LocalEffects.current
                val edge = with(androidx.compose.ui.platform.LocalDensity.current) { ROW_FADE.toPx() }
                LaunchedEffect(chosen, lap) {
                    repeat(2) { androidx.compose.runtime.withFrameNanos { } }
                    val row = view?.takeIf { it.isAttached } ?: return@LaunchedEffect
                    val chip = spot.chip?.takeIf { it.isAttached } ?: return@LaunchedEffect
                    val by = intoView(row.localPositionOf(chip, androidx.compose.ui.geometry.Offset.Zero).x, chip.size.width.toFloat(), row.size.width.toFloat(), edge)
                    if (by != 0f) { if (moving) scroll.animateScrollBy(by) else scroll.scrollBy(by) }
                }
                Row(Modifier.onGloballyPositioned { view = it }.fadeRight().horizontalScroll(scroll), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
                    Row(Modifier.clearAndSetSemantics {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                    CompositionLocalProvider(LocalRowSpot provides spot) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                    }
                    Row(Modifier.clearAndSetSemantics {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                }
            }
        }.map { it.measure(constraints.copy(minWidth = 0)) }
        val w = shown.maxOfOrNull { it.width } ?: 0
        val h = shown.maxOfOrNull { it.height } ?: 0
        layout(w, h) { shown.forEach { it.place(0, 0) } }
    }
}

/** A row that goes on past the edge fades out there: a name cut in half reads as a fault. */
private fun Modifier.fadeRight(): Modifier = this
    .graphicsLayer(compositingStrategy = androidx.compose.ui.graphics.CompositingStrategy.Offscreen)
    .drawWithContent {
        drawContent()
        val wide = ROW_FADE.toPx()
        drawRect(
            brush = androidx.compose.ui.graphics.Brush.horizontalGradient(listOf(Color.Black, Color.Transparent), startX = size.width - wide, endX = size.width),
            topLeft = androidx.compose.ui.geometry.Offset(size.width - wide, 0f),
            size = androidx.compose.ui.geometry.Size(wide, size.height),
            blendMode = androidx.compose.ui.graphics.BlendMode.DstIn,
        )
    }

private val ROW_FADE = 40.dp

/** The gap between the row's groups: a short line. */
@Composable
internal fun RowGap() = Box(Modifier.size(width = 1.dp, height = 24.dp).background(Midnight.line2))

/** One tab of the strip: Sounds and Chat carry their icon, so they read apart from pages. */
@Composable
internal fun TabChip(tab: Tab, chosen: Boolean, onClick: () -> Unit) {
    val name = tabName(tab)
    Row(
        Modifier
            .markChosen(chosen)
            .heightIn(min = ROW_CHIP)
            .background(if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .then(if (chosen) Modifier.border(1.dp, Midnight.line2, Shapes.s) else Modifier)
            .clickable(role = Role.Tab, onClick = onClick)
            .semantics { selected = chosen }
            .padding(horizontal = Space.x4, vertical = Space.x3),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        if (tab is Tab.Extra) Icon(if (tab.id == CHAT_TAB) "chat" else "sound", if (chosen) Midnight.text else Midnight.text2, 18.dp)
        if (tab is Tab.OfPage && tab.page.icon in ICONS) Icon(tab.page.icon, if (chosen) Midnight.text else Midnight.text2, 18.dp)
        BasicText(name, style = TextStyle(fontFamily = AppFonts.sans, color = if (chosen) Midnight.text else Midnight.text2, fontSize = Type.body, fontWeight = if (chosen) FontWeight.Medium else FontWeight.Normal))
    }
}

/**
 * The screen's margins (Material 3; plan 4.7): 16 dp at the sides on a phone, 24 dp on a
 * tablet or an open foldable; 12 dp top and bottom, so a phone on its side keeps its rows.
 */
fun Modifier.windowMargin(): Modifier = this.layout { measurable, constraints ->
    val roomy = constraints.maxWidth.toDp() >= 600.dp && constraints.maxHeight.toDp() >= 480.dp
    val side = (if (roomy) 24.dp else 16.dp).roundToPx()
    val top = 12.dp.roundToPx()
    val placeable = measurable.measure(constraints.offset(-2 * side, -2 * top))
    layout(placeable.width + 2 * side, placeable.height + 2 * top) { placeable.place(side, top) }
}

/**
 * A sheet that rises from the bottom over a dimmed screen: a handle, a title with Close,
 * and its own scrolling. A tap on the dimmed part closes it too. Like every pop-up (plan 4.8):
 * a header (title and Close), content that scrolls, and a footer, under a line, for the
 * sheet's named buttons when it has any.
 */
@Composable
fun BottomSheet(title: String, onClose: () -> Unit, header: (@Composable () -> Unit)? = null, footer: (@Composable () -> Unit)? = null, content: @Composable () -> Unit) {
    val closeWords = t("Close")
    // It rises and fades in (Material 3's emphasized decelerate, 300 ms); at once with
    // Effects off
    val moving = LocalEffects.current
    val shown = remember { androidx.compose.animation.core.Animatable(if (moving) 0f else 1f) }
    LaunchedEffect(Unit) {
        shown.animateTo(1f, androidx.compose.animation.core.tween(300, easing = androidx.compose.animation.core.CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)))
    }
    androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxSize()) {
        val tall = maxHeight * 0.85f
        val rise = with(androidx.compose.ui.platform.LocalDensity.current) { 48.dp.toPx() }
        Box(
            Modifier.fillMaxSize()
                .graphicsLayer { alpha = shown.value }
                .background(Midnight.scrim)
                .clickable(role = Role.Button, onClickLabel = closeWords, onClick = onClose)
                // TalkBack names the dimmed part, as Material's own sheets do (plan 8.29)
                .semantics { contentDescription = closeWords },
        )
        Column(
            Modifier.align(Alignment.BottomCenter).fillMaxWidth()
                .graphicsLayer { alpha = shown.value; translationY = (1f - shown.value) * rise }
                .widthIn(max = 640.dp)
                .heightIn(max = tall)
                .background(Midnight.surface2, RoundedCornerShape(topStart = Radius.l, topEnd = Radius.l))
                // A screen reader says the sheet's name as it opens
                .semantics { paneTitle = title }
                // Taps on the sheet itself stay on the sheet
                .pointerInput(Unit) { detectTapGestures { } }
                // The phone's bars only below and beside: the sheet starts low on the
                // screen, so the status bar's room on top was an empty band (plan 6.44)
                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal))
                .padding(horizontal = Space.x4),
        ) {
            Box(Modifier.align(Alignment.CenterHorizontally).padding(top = Space.x3).size(width = 36.dp, height = 4.dp).background(Midnight.line2, RoundedCornerShape(2.dp)))
            Row(Modifier.padding(top = Space.x1), verticalAlignment = Alignment.CenterVertically) {
                BasicText(title, modifier = Modifier.weight(1f).semantics { heading() }, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.subtitle, fontWeight = FontWeight.SemiBold))
                Box(
                    Modifier.size(48.dp).clickable(role = Role.Button, onClick = onClose).saysOnly(closeWords),
                    contentAlignment = Alignment.Center,
                ) { BasicText("✕", style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.subtitle)) }
            }
            header?.invoke()
            Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(bottom = Space.x4)) { content() }
            if (footer != null) {
                Box(Modifier.fillMaxWidth().height(1.dp).background(Midnight.line2))
                Row(
                    Modifier.fillMaxWidth().padding(vertical = Space.x3),
                    horizontalArrangement = Arrangement.spacedBy(Space.x2, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                ) { footer() }
            }
        }
    }
}


/** The status line during a call: "In a call · Teams · 12:34". */
@Composable
fun callStatusWords(app: String, seconds: Long): String = t("In a call") + " · " + app + " · " + streamTimeWords(seconds)

/**
 * The deck's name and one line under it (plan 4.2 and 5.1): what's on air in words, or a
 * note from the PC for a moment. "OBS is closed" opens what to do (plan 6.95).
 */
@Composable
internal fun DeckTitle(deck: Deck, state: JsonObject?, note: String?, side: Boolean, modifier: Modifier) {
    // The deck and what it's doing are one thing to hear, unless a part of it can be tapped
    val whole = note.isNullOrBlank() && statusWords(state) != "OBS is closed"
    Column(
        modifier.heightIn(min = 44.dp).then(if (whole) Modifier.semantics(mergeDescendants = true) {} else Modifier),
        verticalArrangement = Arrangement.Center,
    ) {
        // A note too long for its line has the name's line too while it shows: "Can't pause:
        // OBS records at…" was cut before the part that says what to change
        var twoLines by remember(note) { mutableStateOf(false) }
        if (!twoLines) BasicText(deck.name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = if (side) Type.subtitle else Type.titleS, fontWeight = FontWeight.SemiBold))
        // A note takes the status line for a moment (plan 5.5): never over the keys, and
        // nothing moves; screen readers hear it as it comes
        val call = callNow(state)
        if (note.isNullOrBlank() && call != null && !liveAny(state)) {
            // In a call and not live (final design, Meetings deck): the call's time in the
            // status line, a tick a second on this phone's own clock from the PC's last word
            var since by remember(call) { mutableLongStateOf(0L) }
            LaunchedEffect(call) {
                val arrived = kotlin.time.TimeSource.Monotonic.markNow()
                while (true) {
                    kotlinx.coroutines.delay(1000)
                    since = arrived.elapsedNow().inWholeSeconds
                }
            }
            BasicText(
                callStatusWords(call.app, callSeconds(call, since)),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.okText, fontSize = if (side) Type.caption else Type.body),
            )
        } else if (note.isNullOrBlank()) {
            val status = statusWords(state)
            // Tap the status to fix it (plan 6.95): OBS closed says why and what to do
            var why by remember { mutableStateOf(false) }
            val fixable = status == "OBS is closed"
            BasicText(
                t(status) + if (fixable) "  ›" else "",
                // The largest text: which scene is on air still shows, on a second line
                maxLines = if (LocalDensity.current.fontScale >= 1.3f && !side) 2 else 1,
                overflow = TextOverflow.Ellipsis,
                modifier = if (fixable) Modifier.heightIn(min = 24.dp).clickable(role = Role.Button, onClickLabel = t("What to do")) { why = !why } else Modifier,
                style = TextStyle(fontFamily = AppFonts.sans, color = if (fixable) Midnight.link else Midnight.text2, fontSize = if (side) Type.caption else Type.body),
            )
            if (fixable && why) {
                BasicText(
                    t(obsClosedHelp),
                    modifier = Modifier.padding(top = Space.x1),
                    style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.caption),
                )
            }
        } else {
            val said = t(note)
            BasicText(
                said, maxLines = if (twoLines) 2 else 1, overflow = TextOverflow.Ellipsis,
                onTextLayout = { if (it.hasVisualOverflow) twoLines = true },
                modifier = Modifier.semantics { liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Polite },
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = if (side) Type.caption else Type.body, fontWeight = FontWeight.Medium),
            )
        }
    }
}
