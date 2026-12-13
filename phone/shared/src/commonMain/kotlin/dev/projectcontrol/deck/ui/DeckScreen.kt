// The phone's Deck: the keys as the PC sends them, each saying what OBS confirmed, and
// Panic always at the bottom. Keys are at least 96 dp tall, words always say the state
// (never colour alone), and a key that ends a stream must be held (CLAUDE.md).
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
 * How big keys are (Look). Large and Medium keep keys at least 96 dp tall; Small and List
 * fit more keys, at least 56 dp (CLAUDE.md).
 */
enum class KeySize(val words: String, val columnWidth: Int, val height: Int) {
    Large("Large", 140, 112),
    Medium("Medium", 104, 96),
    Small("Small", 72, 56),
    List("List", 600, 56),
}

/** How many keys fit across `width` dp at a key size: Compose's own rule for an
 *  adaptive grid with the deck's 10 dp gaps. A 360 dp phone (336 dp inside the
 *  margins) gets 2 Large, 3 Medium or 4 Small keys. */
fun columnsFor(width: Int, size: KeySize): Int = maxOf(1, (width + KEY_GAP) / (size.columnWidth + KEY_GAP))

const val KEY_GAP = 10

/**
 * Any stream on air (plan 6.68): OBS's own or the vertical one. A PC from before sends
 * only `live`, OBS's own stream.
 */
fun liveAny(state: JsonObject?): Boolean =
    (state?.get("liveAny") as? JsonPrimitive)?.booleanOrNull ?: ((state?.get("live") as? JsonPrimitive)?.booleanOrNull == true)

/** What to do when OBS is closed (plan 6.95), the steps the PC's connection check gives. */
const val obsClosedHelp = "Open OBS on your PC. In OBS, Tools › WebSocket Server Settings: turn on the server. If it asks for a password, type it in the PC app's Settings › OBS Studio."

/** The top line: what's on air and whether OBS is there, in words. */
fun statusWords(state: JsonObject?): String {
    // A deck for work only never looks for OBS: no word about it
    if ((state?.get("usesObs") as? JsonPrimitive)?.booleanOrNull == false) return "Your PC is connected"
    if (state == null || (state["obs"] as? JsonPrimitive)?.contentOrNull != "connected") return "OBS is closed"
    val scene = (state["scene"] as? JsonPrimitive)?.contentOrNull.orEmpty()
    val live = (state["live"] as? JsonPrimitive)?.booleanOrNull == true
    val verticalScene = ((state["vertical"] as? JsonObject)?.get("scene") as? JsonPrimitive)?.contentOrNull.orEmpty()
    return when {
        live && scene.isNotEmpty() -> "On air: $scene"
        live -> "On air"
        // Only the vertical stream is live: on air all the same, with its scene
        liveAny(state) && verticalScene.isNotEmpty() -> "On air (vertical): $verticalScene"
        liveAny(state) -> "On air (vertical)"
        scene.isNotEmpty() -> "Off air: $scene"
        else -> "Off air"
    }
}

@Composable
fun DeckScreen(
    deck: Deck,
    state: JsonObject?,
    onPress: (Key) -> Unit,
    onPanic: () -> Unit,
    /** A key's long press or two taps: the key, and "long_press" or "double_tap". */
    onSlot: (Key, String) -> Unit = { _, _ -> },
    onUndo: () -> Unit = {},
    /** The PC's last answer ("Hidden. Tap Undo to bring it back."), shown until the next. */
    toast: String? = null,
    /** The PC said this note's tap worked, and it isn't Panic's or Undo's: it may wait
     *  while live. Failures, Panic, Undo and the phone's own cues always show. */
    toastHoldable: Boolean = false,
    /** Mic Guard's warnings now, by kind ("mic_guard", "silent_mic"), in the PC's words. */
    alerts: Map<String, String> = emptyMap(),
    onMeantIt: () -> Unit = {},
    /** Mic Guard's warning: unmute the mic it watches (done when OBS says so). */
    onGuardUnmute: () -> Unit = {},
    /** Mic Guard quiet for 10 minutes; it turns back on by itself. */
    onGuardPause: () -> Unit = {},
    /** A silent mic: open its settings in OBS, on the PC. */
    onMicSettings: () -> Unit = {},
    onGuardResume: () -> Unit = {},
    /** The local time ("21:40") for the PC's seconds since 1970, or null once it has passed. */
    clockAt: (Long) -> String? = { null },
    /** Put another deck on this phone (and the PC's other phones). */
    onUseDeck: (String) -> Unit = {},
    /** "mic" or "desktop": a new volume (0 to 100), or mute true/false. */
    onVolume: (String, Int) -> Unit = { _, _ -> },
    onMute: (String, Boolean) -> Unit = { _, _ -> },
    keySize: KeySize = KeySize.Medium,
    onKeySize: (KeySize) -> Unit = {},
    /** This phone's order of this deck's pages, and the hidden ones. */
    pageLayout: PageLayout = PageLayout(),
    onPageLayout: (PageLayout) -> Unit = {},
    /** Text size in percent, 100 to 200. */
    textSize: Int = 100,
    onTextSize: (Int) -> Unit = {},
    /** Panic at the left end of the bar; on its side Panic stays at the bottom corner. */
    panicLeft: Boolean = false,
    onPanicLeft: (Boolean) -> Unit = {},
    effects: Effects = Effects.Auto,
    onEffects: (Effects) -> Unit = {},
    /** The PC's sound board: (id, name), in order. */
    sounds: kotlin.collections.List<BoardSound> = emptyList(),
    onSound: (String) -> Unit = {},
    onStopSound: () -> Unit = {},
    /** Test mode: board sounds reach only the streamer's headphones (the PC says when it's on). */
    onSoundTest: (Boolean) -> Unit = {},
    /** Tally: the scene this phone watches; while it's on air the whole screen says so. */
    tallyScene: String? = null,
    onTallyScene: (String?) -> Unit = {},
    /** The desk sign this phone shows, or none. */
    deskSign: String? = null,
    jobChat: Boolean? = null,
    onJobChatTaken: () -> Unit = {},
    onDeskSign: (String?) -> Unit = {},
    /** The tablet's Work panel: what the desk sign phones show, through the PC. */
    onPutUpSign: (String) -> Unit = {},
    /** Chat, newest last, read by the phone itself. */
    chat: kotlin.collections.List<dev.projectcontrol.deck.chat.ChatLine> = emptyList(),
    /** Chat pinned and hidden on this phone; both clear when the stream ends. */
    chatPinned: dev.projectcontrol.deck.chat.ChatLine? = null,
    chatHidden: kotlin.collections.List<dev.projectcontrol.deck.chat.ChatLine> = emptyList(),
    onChatPin: (dev.projectcontrol.deck.chat.ChatLine?) -> Unit = {},
    /** Mark this moment, from a chat line's hold sheet: a mark for After the stream. */
    onChatMark: () -> Unit = {},
    onChatHide: (dev.projectcontrol.deck.chat.ChatLine) -> Unit = {},
    onChatUndoHide: () -> Unit = {},
    /** The Preview page: open (the phone then asks for a picture about every 2 s), and its pictures. */
    previewOpen: Boolean = false,
    onPreview: (Boolean) -> Unit = {},
    programPicture: Pair<String, androidx.compose.ui.graphics.ImageBitmap>? = null,
    previewPicture: Pair<String, androidx.compose.ui.graphics.ImageBitmap>? = null,
    onPreviewFirst: (Boolean) -> Unit = {},
    onPutInPreview: (String) -> Unit = {},
    onAir: () -> Unit = {},
    onTransition: (String) -> Unit = {},
    /** What keys say while their taps wait for OBS, by key id. */
    keyWords: Map<String, String> = emptyMap(),
    /** Live numbers from OBS's stream status, and whether this page wants them. */
    numbers: JsonObject? = null,
    onWantNumbers: (Boolean) -> Unit = {},
    /** First time on the phone: the tour card shown now, or null once it's done. */
    tourStep: Int? = null,
    onTourNext: () -> Unit = {},
    onTourSkip: () -> Unit = {},
    /** The show plan and its timers, kept on this phone. */
    plan: kotlin.collections.List<Part> = emptyList(),
    planRun: PlanRun? = null,
    clock: Long = 0,
    reminder: Int = 0,
    onPlan: (kotlin.collections.List<Part>) -> Unit = {},
    onStartPlan: () -> Unit = {},
    onNextPart: () -> Unit = {},
    onStopPlan: () -> Unit = {},
    onReminder: (Int) -> Unit = {},
    /** Break: the scene that was on air before it, while on a break. */
    breakFrom: String? = null,
    onBreak: () -> Unit = {},
    onBack: () -> Unit = {},
    /** The focus ring and its quiet Done? prompt. */
    focus: FocusRun? = null,
    focusAsk: Boolean = false,
    onFocus: (Int) -> Unit = {},
    onFocusBreak: () -> Unit = {},
    onFocusStop: () -> Unit = {},
    signFollows: Boolean = false,
    onSignFollows: (Boolean) -> Unit = {},
    /** A light tick under the finger: one per dial step. */
    onTick: () -> Unit = {},
    language: Language = Language.English,
    onLanguage: (Language) -> Unit = {},
    /** The bar's Mic: OBS's mic, muted or on, as OBS confirms. */
    onMic: () -> Unit = {},
    /** This phone's own choices in Look: buzz, upright, bars, screen on, dim. */
    options: PhoneOptions = PhoneOptions(),
    onOptions: (PhoneOptions) -> Unit = {},
    /** This phone's name on the PC, as last set here, and Rename and Unpair. */
    phoneName: String = "",
    onRename: (String) -> Unit = {},
    onUnpair: () -> Unit = {},
    /** "Phone battery 15%: plug it in", while live and low. */
    battery: String? = null,
    /** Clock or Helper, the PC's whole-screen jobs; Deck goes back to the keys. */
    jobScreen: String? = null,
    onJobScreen: (String?) -> Unit = {},
    /** The page open at first: "plan", "focus", "sounds", "look" or "levels" (the website's pictures). */
    opensOn: String? = null,
) {
    var showChat by remember { mutableStateOf(false) }
    // The PC gave this phone a job: chat opens for Chat and closes for the others, once
    // (it can still be opened or closed here)
    androidx.compose.runtime.LaunchedEffect(jobChat) {
        jobChat?.let { showChat = it; onJobChatTaken() }
    }
    var showPlan by remember { mutableStateOf(opensOn == "plan") }
    var showFocus by remember { mutableStateOf(opensOn == "focus") }
    // Done? takes the deck's place: Preview's pictures stop, as when its page closes
    LaunchedEffect(focusAsk) { if (focusAsk && previewOpen) onPreview(false) }
    if (deskSign != null) {
        DeskSign(deskSign, onDeskSign)
        return
    }
    if (tallyScene != null) {
        TallyScreen(tallyScene, tallyState(tallyScene, state, linked = true)) { onTallyScene(null) }
        return
    }
    if (jobScreen == "clock") {
        val part = planRun?.let { run -> plan.getOrNull(run.index)?.name }
        val left = planRun?.let { leftWords(partLeft(plan, it, clock)) }
        ClockScreen(state, numbers, onWantNumbers, part, left, breakFrom != null) { onWantNumbers(false); onJobScreen(null) }
        return
    }
    if (jobScreen == "helper") {
        HelperScreen(
            state, alerts, (state?.get("canUndo") as? JsonPrimitive)?.booleanOrNull == true,
            onMeantIt, onGuardUnmute, onGuardPause, onMicSettings, onPanic, onUndo,
        ) { onJobScreen(null) }
        return
    }
    var showSounds by remember { mutableStateOf(opensOn == "sounds") }
    var showLook by remember { mutableStateOf(opensOn == "look") }
    var settingsTab by remember { mutableStateOf("Look") }
    var showLevels by remember { mutableStateOf(opensOn == "levels") }
    // A slider key's sheet (plan 6.50): its sound's volume, as OBS confirmed it
    var sliderKey by remember { mutableStateOf<Key?>(null) }
    // Back closes what you opened, the top one first; a page this phone opens on stays
    val openedByYou = listOf(
        showLook to { showLook = false },
        (sliderKey != null) to { sliderKey = null },
        (showLevels && opensOn != "levels") to { showLevels = false },
        (showPlan && opensOn != "plan") to { showPlan = false },
        (showFocus && opensOn != "focus") to { showFocus = false },
        (showSounds && opensOn != "sounds") to { showSounds = false },
        showChat to { showChat = false },
    ).firstOrNull { it.first }?.second
    CloseOnBack(openedByYou != null) { openedByYou?.invoke() }
    // Hold pop-ups while live: the last note waits for the stream to end
    val liveNow = liveAny(state)
    var heldNote by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(toast, liveNow, options.holdPopups) {
        if (options.holdPopups && liveNow && toastHoldable && !toast.isNullOrBlank()) heldNote = toast
        if (!liveNow && heldNote != null) {
            kotlinx.coroutines.delay(8_000)
            heldNote = null
        }
    }
    var dialStep by remember { mutableStateOf(DialStep.Normal) }
    // A folder key opens its own pages here; Back returns to the deck
    var folder by remember(deck.id) { mutableStateOf<Key?>(null) }
    val press: (Key) -> Unit = { key ->
        when {
            key.kind == "group" -> folder = key
            // A slider key opens its slider once the PC knows the volume; until then a
            // press answers why (OBS is closed)
            key.kind == SLIDER_KIND && sliderLevel(key, state) != null -> sliderKey = key
            else -> onPress(key)
        }
    }
    val canUndo = (state?.get("canUndo") as? JsonPrimitive)?.booleanOrNull == true
    var pageIndex by remember(deck.id) { mutableIntStateOf(0) }
    // Shift: the next tap runs a key's Shift job, then Shift turns off by itself
    var shiftOn by remember(deck.id) { mutableStateOf(false) }
    // A tapped sound says Starting… until OBS says it's playing, for up to 2 s
    val playing = nowPlaying(state)
    var startingSound by remember { mutableStateOf<String?>(null) }
    var soundGroup by remember { mutableStateOf<String?>(null) }
    androidx.compose.runtime.LaunchedEffect(startingSound) {
        if (startingSound != null) {
            kotlinx.coroutines.delay(2000)
            startingSound = null
        }
    }
    // On its side the bar becomes a rail on the right, Panic still at the bottom corner
    // Whether chat sits beside the keys (a tablet): the sheet's list then leaves it out
    var besideNow by remember { mutableStateOf(false) }
    val hasChat = deck.twitch != null || deck.youtube != null || deck.kick != null
    androidx.compose.runtime.CompositionLocalProvider(LocalShowWords provides options.barWords) {
    Box(Modifier.fillMaxSize().background(Midnight.bg)) {
    // The background glow (plan 5.12): the accent, faint, from the top centre; never a signal
    if (Midnight.glow) {
        val glowColour = Midnight.accent.copy(alpha = 0.18f)
        Box(
            Modifier.fillMaxSize().drawBehind {
                drawRect(
                    androidx.compose.ui.graphics.Brush.radialGradient(
                        listOf(glowColour, androidx.compose.ui.graphics.Color.Transparent),
                        center = androidx.compose.ui.geometry.Offset(size.width / 2, 0f),
                        radius = size.width * 0.9f,
                    ),
                )
            },
        )
    }
    androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding().windowMargin()) {
    val side = onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())
    // A tablet 900 wide or more keeps chat, or the work panel, beside the keys
    val wide = maxWidth.value.toInt()
    val beside = !side && hasSidePanel(wide)
    SideEffect { besideNow = beside }
    // On a tablet chat sits beside the keys, so it isn't a tab there
    val strip = pcTabs(deck, deck.pages, hasChat && !beside)
    var panel by remember(hasChat) { mutableStateOf(if (hasChat) SidePanel.Chat else SidePanel.Work) }
    val workBeside = beside && panel == SidePanel.Work
    // The dock's tools (plan 5.8): the pages the one row opens, one tap from the thumb
    val obsOpenNow = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
    // Pages come in the PC's order (owner, 11 Dec): arranging them is a PC job, not the phone's
    val tabsShown = strip.map { it.id }
    // Modules switched off on the PC (plan 6.35): Streaming's tools and Work's Focus hide
    var locked by remember { mutableStateOf(false) }
    val streamingOn = "streaming" !in deck.modulesOff
    val workOn = "work" !in deck.modulesOff
    val dockTools = options.dockTools.mapNotNull { tool ->
        when (tool) {
            "sounds" -> if (sounds.isEmpty() || SOUNDS_TAB !in tabsShown) null else DockTool("sound", t("Sounds"), showSounds) {
                showSounds = !showSounds
                if (showSounds) { showChat = false; showPlan = false; showFocus = false; onPreview(false) }
            }
            "chat" -> if (!hasChat || beside || CHAT_TAB !in tabsShown) null else DockTool("chat", t("Chat"), showChat) {
                showChat = !showChat
                if (showChat) { showSounds = false; showPlan = false; showFocus = false; onPreview(false) }
            }
            "preview" -> if (!streamingOn || (!obsOpenNow && !previewOpen)) null else DockTool("eye", t("Preview"), previewOpen) {
                onPreview(!previewOpen)
                showChat = false
            }
            "plan" -> if (!streamingOn) null else DockTool("list", t("Plan"), showPlan) {
                showPlan = !showPlan
                if (showPlan) { showChat = false; showFocus = false; onPreview(false) }
            }
            "focus" -> if (workBeside || !workOn) null else DockTool("hourglass", t("Focus"), showFocus) {
                showFocus = !showFocus
                if (showFocus) { showPlan = false; showChat = false; onPreview(false) }
            }
            "levels" -> if (!streamingOn || levelsOf(state).isEmpty()) null else DockTool("gauge", t("Levels"), showLevels) { showLevels = !showLevels }
            // Lock the deck (plan 5.18): keys ignore taps; Panic, the mic and Undo still work
            "lock" -> DockTool("lock", t("Lock the deck"), locked) { locked = true }
            else -> null
        }
    }
    // The open deck page, for its own bar pins (plan 6.61); a folder keeps its page's bar
    val barPage = if (folder == null) strip.filterIsInstance<Tab.OfPage>().map { it.page }.getOrNull(pageIndex) else null
    Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
    // On its side the dock is a rail: on the left when the person chose Panic on the left
    if (side && panicLeft) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, rail = true, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, showWords = options.barWords)
    Column(Modifier.weight(1f).fillMaxHeight()) {
        val open = folder
        // The strip: pages with Sounds and Chat among them (a folder: only its pages)
        val tabs = if (open != null) open.pages.map { Tab.OfPage(it) } else strip
        val pages = tabs.filterIsInstance<Tab.OfPage>().map { it.page }
        val page = pages.getOrNull(pageIndex) ?: pages.firstOrNull()
        // The one row (plan 5.1): the tools as icons, then the pages, then the decks, each
        // group apart from the next; a folder shows only its pages
        val obsOpen = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
        val planWords = planRun?.let { leftWords(partLeft(plan, it, clock)) }
        val focusWords = focus?.let { leftWords(focusLeft(it, clock).coerceAtLeast(0)) } ?: if (focusAsk) t("Done?") else null
        val manyDecks = deck.decks.size > 1 && open == null
        // The tools on the row (plan 6.25): where the PC put them, and only when they can open
        val toolChips: Map<String, @Composable () -> Unit> = if (open != null) emptyMap() else buildMap {
            if (streamingOn && (obsOpen || previewOpen)) put("preview") { ToolChip("eye", "Preview", previewOpen) { onPreview(!previewOpen); showChat = false } }
            if (streamingOn && planWords == null) put("plan") { ToolChip("list", "Plan", showPlan) { showPlan = !showPlan; if (showPlan) { showChat = false; showFocus = false; onPreview(false) } } }
            if (workOn && focusWords == null && !workBeside) put("focus") {
                ToolChip("hourglass", "Focus", showFocus) {
                    showFocus = !showFocus
                    if (showFocus) { showPlan = false; showChat = false; onPreview(false) }
                }
            }
            if (streamingOn && levelsOf(state).isNotEmpty()) put("levels") { ToolChip("gauge", "Levels", showLevels) { showLevels = !showLevels } }
        }
        val row = if (open != null) tabs.map { RowItem.OfTab(it) } else pcRow(deck, tabs) { it in toolChips }
        val tools = row.filterIsInstance<RowItem.Tool>()
        val hasRow = tools.isNotEmpty() || tabs.size > 1 || manyDecks
        val tabStrip: @Composable (Modifier) -> Unit = { modifier ->
            val chatShown = showChat && !beside
            // The row in the PC's order (plan 6.25): pages, Sounds, Chat, the tools and lines
            // where Edit deck put them; the decks at the end
            LoopRow(modifier) {
                // One page alone shows no tabs: only the tools, with lines only between things
                val drawn = tidyLines(if (tabs.size > 1) row else row.filter { it !is RowItem.OfTab })
                drawn.forEach { item ->
                    if (item is RowItem.Line) { RowGap(); return@forEach }
                    if (item is RowItem.Tool) { toolChips[item.name]?.invoke(); return@forEach }
                    val tab = (item as RowItem.OfTab).tab
                    val chosen = when (tab.id) {
                        CHAT_TAB -> chatShown
                        SOUNDS_TAB -> showSounds && !chatShown
                        else -> !chatShown && !showSounds && (tab as? Tab.OfPage)?.page == page
                    }
                    TabChip(tab, chosen) {
                        showPlan = false
                        showFocus = false
                        if (previewOpen) onPreview(false)
                        showChat = tab.id == CHAT_TAB
                        showSounds = tab.id == SOUNDS_TAB
                        if (tab is Tab.OfPage) pageIndex = pages.indexOf(tab.page).coerceAtLeast(0)
                    }
                }
                if (manyDecks) {
                    if (tabs.size > 1 || tools.isNotEmpty()) RowGap()
                    deck.decks.forEachIndexed { i, each -> DeckChip(each, each == deck.name, deck.deckIcons.getOrNull(i).orEmpty()) { if (each != deck.name) onUseDeck(each) } }
                }
            }
        }
        val note = noteToShow(toast, heldNote, liveNow, options.holdPopups && toastHoldable)
        // One line on top (plan 4.2 and 5.1): the deck's name and Look; on its side the one
        // row joins the same line, so the keys get the height.
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            // You, or the logo: tap for Settings (plan 5.13), as apps put the account menu
            val settingsWords = t("Settings")
            val face = if (side) 32.dp else 40.dp
            Box(
                Modifier.size(48.dp).clip(androidx.compose.foundation.shape.CircleShape)
                    .background(if (showLook) Midnight.surface3 else Color.Transparent)
                    .clickable(role = Role.Button) { showLook = !showLook }
                    .semantics { contentDescription = settingsWords },
                contentAlignment = Alignment.Center,
            ) {
                if (deck.mePicture.isNotEmpty() || deck.meName.isNotBlank()) MeAvatar(deck, face) else Mark(face, settingsWords)
            }
            Column(
                (if (side) Modifier.widthIn(max = 200.dp) else Modifier.weight(1f)).heightIn(min = 44.dp),
                verticalArrangement = Arrangement.Center,
            ) {
                BasicText(deck.name, maxLines = 1, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = if (side) Type.subtitle else Type.titleS, fontWeight = FontWeight.SemiBold))
                // A note takes the status line for a moment (plan 5.5): never over the keys, and
                // nothing moves; screen readers hear it as it comes
                if (note.isNullOrBlank()) {
                    val status = statusWords(state)
                    // Tap the status to fix it (plan 6.95): OBS closed says why and what to do
                    var why by remember { mutableStateOf(false) }
                    val fixable = status == "OBS is closed"
                    BasicText(
                        t(status) + if (fixable) "  ›" else "",
                        maxLines = 1,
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
                        said, maxLines = 1, overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.semantics { contentDescription = said; liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Polite },
                        style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = if (side) Type.caption else Type.body, fontWeight = FontWeight.Medium),
                    )
                }
            }
            if (side && hasRow) tabStrip(Modifier.weight(1f))
            // A running plan or focus timer stays in sight: it's live
            if (planWords != null) Chip(planWords, showPlan, own = true) { showPlan = !showPlan; if (showPlan) { showChat = false; showFocus = false; onPreview(false) } }
            if (focusWords != null && !workBeside) Chip(focusWords, showFocus, own = true) {
                showFocus = !showFocus
                if (showFocus) { showPlan = false; showChat = false; onPreview(false) }
            }
        }
        // Numbers are asked for only while a key showing one is on screen
        val focusHere = (showFocus || focusAsk) && !workBeside
        val wantNumbers = !(showChat && !beside) && !previewOpen && !showPlan && !focusHere && wantsNumbers(page?.keys.orEmpty())
        androidx.compose.runtime.DisposableEffect(wantNumbers) {
            onWantNumbers(wantNumbers)
            onDispose { onWantNumbers(false) }
        }
        if (open != null) {
            Row(Modifier.padding(top = Space.x2), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Chip("Back", false) { folder = null; pageIndex = 0 }
                BasicText(open.label, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium))
            }
        }
        if (!side && hasRow) tabStrip(Modifier.padding(vertical = Space.x2))
        val hasShift = page?.keys.orEmpty().any { it.shift != null }
        if (!hasShift) shiftOn = false
        if (hasShift && !showSounds) {
            Row(Modifier.padding(bottom = Space.x1), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Chip("Shift", shiftOn) { shiftOn = !shiftOn }
                if (shiftOn) BasicText(t("The next tap runs a key's Shift job"), style = TextRole.label)
            }
        }
        val pausedUntil = (state?.get("guardPausedUntil") as? JsonPrimitive)?.longOrNull?.let(clockAt)
        if (pausedUntil != null) {
            val words = "${t("Mic Guard paused until")} $pausedUntil"
            Row(
                Modifier.fillMaxWidth().padding(top = Space.x2)
                    .background(Midnight.surface2, Shapes.m)
                    .semantics { contentDescription = words }
                    .padding(horizontal = Space.x3, vertical = Space.x2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BasicText(words, modifier = Modifier.weight(1f), style = TextRole.muted)
                AlertButton(t("Turn on now"), Midnight.surface3, onGuardResume)
            }
        }
        // A swipe sideways moves through every tab of the row, Sounds and Chat included
        // (plan 6.43); Chat beside the keys stays where it is
        val swipeTabs = tabs.filter { it.id != CHAT_TAB || !beside }
        val chatHere = showChat && !beside
        val tabHere = swipeTabs.indexOfFirst {
            when (it.id) {
                CHAT_TAB -> chatHere
                SOUNDS_TAB -> showSounds && !chatHere
                else -> !chatHere && !showSounds && (it as? Tab.OfPage)?.page == page
            }
        }.coerceAtLeast(0)
        val goToTab: (Int) -> Unit = { at ->
            swipeTabs.getOrNull(at)?.let { tab ->
                showChat = tab.id == CHAT_TAB
                showSounds = tab.id == SOUNDS_TAB
                if (tab is Tab.OfPage) pageIndex = pages.indexOf(tab.page).coerceAtLeast(0)
            }
        }
        val swipeable = swipeTabs.size > 1 && !previewOpen && !showPlan && !focusHere
        // Taps and the grid's own scroll are untouched
        val swipe = if (swipeable) Modifier.pointerInput(swipeTabs, tabHere) {
            var moved = 0f
            detectHorizontalDragGestures(
                onDragStart = { moved = 0f },
                onDragEnd = { goToTab(turnPage(tabHere, swipeTabs.size, moved / density)) },
            ) { _, amount -> moved += amount }
        } else Modifier
        // The page, with Mic Guard's warnings and Levels laid over its top (plan 5.20): they
        // never push the keys down, so a tap aimed at a key can't land on another, and the
        // bottom row never leaves the screen. The bar below is never covered
        val covered = alerts.isNotEmpty() || showLevels
        var coverBottom by remember { mutableStateOf(0f) }
        Box(Modifier.weight(1f).testTag("deck-area")) {
        CompositionLocalProvider(LocalCoverBottom provides if (covered) coverBottom else 0f) {
        Column(Modifier.fillMaxSize()) {
        if (focusHere) {
            FocusPage(
                focus, clock, focusAsk, onFocus, onFocusBreak,
                { onFocusStop(); showFocus = false },
                Modifier.weight(1f).padding(vertical = Space.x2), signFollows, onSignFollows,
            )
        } else if (showPlan) {
            PlanPage(
                plan, planRun, clock, obsScenes(state), reminder, onPlan, onStartPlan, onNextPart, onStopPlan, onReminder,
                Modifier.weight(1f).padding(vertical = Space.x2), breakFrom, onBreak, onBack,
            )
        } else if (previewOpen) {
            PreviewPage(
                state, programPicture, previewPicture, onPreviewFirst, onPutInPreview, onAir,
                Modifier.weight(1f).padding(vertical = Space.x2), onTransition, pictures = options.scenePictures,
            )
        } else if (showChat && !beside) {
            ChatPage(
                chat, mentionNames(deck.twitch, deck.youtube, deck.kick), chatPinned, chatHidden,
                onChatPin, onChatHide, onChatUndoHide, Modifier.weight(1f).padding(vertical = Space.x2).then(swipe), onChatMark,
            )
        } else androidx.compose.foundation.layout.BoxWithConstraints(
            Modifier.weight(1f).padding(vertical = Space.x2).then(swipe),
        ) {
        // Square keys sized from the screen (owner, 10 December 2026): upright, three across
        // (four at Small); on its side, six across (owner, 11 Dec), the rest a scroll away
        val inner = maxWidth.value.toInt()
        val list = keySize == KeySize.List
        val sideSize = if (side && !list) sideKey(inner) else null
        val fixed = if (side) null else tabletColumns(wide, keySize) ?: phoneColumns(wide, keySize)
        val across = fixed ?: columnsFor(inner, keySize)
        val keyHeight = when {
            list -> keySize.height
            sideSize != null -> sideSize
            else -> (inner - KEY_GAP * (across - 1)) / across
        }
        LazyVerticalGrid(
            columns = when {
                sideSize != null -> GridCells.Fixed(SIDE_ACROSS)
                fixed != null -> GridCells.Fixed(fixed)
                else -> GridCells.Adaptive(minSize = keySize.columnWidth.dp)
            },
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(KEY_GAP.dp),
            verticalArrangement = Arrangement.spacedBy(KEY_GAP.dp),
        ) {
            if (showSounds) {
                val groups = soundGroups(sounds)
                if (groups.isNotEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                            Chip("All", soundGroup == null || soundGroup !in groups, ticked = true) { soundGroup = null }
                            for (group in groups) Chip(group, soundGroup == group, own = true, ticked = true) { soundGroup = group }
                        }
                    }
                }
                items(soundsShown(sounds, soundGroup), key = { it.id }) { (id, name) ->
                    SoundTile(name, soundStatus(id, playing?.first, startingSound), keyHeight) {
                        startingSound = id
                        onSound(id)
                    }
                }
            } else {
                items(page?.keys.orEmpty(), key = { it.id }) { key ->
                    if (shiftOn && key.shift != null) {
                        KeyTile(shifted(key), null, { shiftOn = false; onSlot(key, SHIFT) }, keyHeight, null, keyWords[key.id], list = list)
                    } else {
                        KeyTile(key, state, { shiftOn = false; press(it) }, keyHeight, numbers, keyWords[key.id], { k, slot -> shiftOn = false; onSlot(k, slot) }, list)
                    }
                }
            }
        }
        // Locked (plan 5.18): a cover over the keys takes every tap; holding it unlocks
        if (locked) {
            val unlockWords = t("Deck locked. Press and hold to unlock")
            val unlockLabel = t("Unlock")
            Box(
                Modifier.matchParentSize()
                    .background(Midnight.bg.copy(alpha = 0.72f), Shapes.l)
                    .pointerInput(Unit) { detectTapGestures(onLongPress = { locked = false }) }
                    .semantics { contentDescription = unlockWords; onLongClick(label = unlockLabel) { locked = false; true } },
                contentAlignment = Alignment.Center,
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.x2)) {
                    Icon("lock", Midnight.text, 32.dp)
                    BasicText(unlockWords, style = TextRole.bodyL)
                }
            }
        }
        }
        }
        }
        // Over the keys: what it covers takes no tap, TalkBack skips the keys under it, and
        // they stay where they are
        if (covered) Column(
            Modifier.fillMaxWidth().align(Alignment.TopCenter).testTag("deck-cover")
                .onGloballyPositioned { coverBottom = it.boundsInRoot().bottom }
                // TalkBack reads the warning before the keys left in sight
                .semantics { isTraversalGroup = true; traversalIndex = -1f }
                .pointerInput(Unit) { detectTapGestures { } },
        ) {
            for ((kind, words) in alerts) {
                AlertBanner(
                    words,
                    onMeantIt = if (kind == "mic_guard") onMeantIt else null,
                    onUnmute = if (kind == "mic_guard") onGuardUnmute else null,
                    onPause = onGuardPause,
                    onMicSettings = if (kind == "silent_mic") onMicSettings else null,
                    meter = options.liveLevels,
                )
            }
            if (showLevels) Column(
                // As tall as its cards need, up to the whole deck: it scrolls only past that
                Modifier.fillMaxWidth().weight(1f, fill = false).padding(top = Space.x2).background(Midnight.surface1, Shapes.l)
                    .verticalScroll(rememberScrollState()).padding(Space.x3),
            ) {
                BasicText(t("Each step of the dial"), modifier = Modifier.padding(bottom = Space.x1), style = TextRole.label)
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    DialStep.entries.forEach { each -> Chip(each.words, each == dialStep) { dialStep = each } }
                }
                for (level in levelsOf(state)) LevelRow(level, onVolume, onMute, dialStep.step, onTick)
            }
        }
        }
        val soundTest = soundTestOn(state)
        if (showSounds && soundTest) {
            Row(
                Modifier.fillMaxWidth().padding(top = Space.x2).background(Midnight.surface2, Shapes.m).padding(horizontal = Space.x3, vertical = Space.x2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BasicText(t("Test mode: only you hear sounds"), modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body))
                Chip("Turn off", false) { onSoundTest(false) }
            }
        } else if (showSounds && sounds.isNotEmpty()) {
            Row(Modifier.padding(top = Space.x2)) { Chip("Test mode", false) { onSoundTest(true) } }
        }
        if (showSounds && sounds.isEmpty()) {
            BasicText(
                t("No sounds yet. Add them on your PC: Sounds, Add a sound."),
                modifier = Modifier.padding(vertical = Space.x2),
                style = TextRole.mutedL,
            )
        }
        if (showSounds && playing != null) {
            Row(Modifier.padding(vertical = Space.x2), verticalAlignment = Alignment.CenterVertically) {
                BasicText(t("Now playing") + ": " + playing.second, modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.okText, fontSize = Type.bodyL))
                Chip("Stop all", false, onClick = onStopSound)
            }
        }
        if (battery != null) {
            BasicText(t(battery), modifier = Modifier.padding(bottom = Space.x1), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.body))
        }
        if (tourStep != null) TourCard(tourStep, onTourNext, onTourSkip)
        // What's new, once after an update; never while live, never over the tour (plan 6.94)
        val aboutApp = LocalAbout.current
        if (tourStep == null && aboutApp.updatedFrom != null && !liveAny(state)) {
            UpdatedCard(aboutApp.version, aboutApp.onWhatsNew, aboutApp.onUpdateSeen)
        }
        // Where you are among the pages: the one you're on is a longer, filled mark. On its
        // side the tabs share the top line and show it, so the keys get the room (owner, 12 Dec).
        // Always just above the bar, after a page's own controls (Test mode on Sounds), so the
        // dots never move from page to page (plan 6.92)
        if (swipeable && !side) PageDots(swipeTabs.map { tabName(it) }, tabHere) { goToTab(it) }
        if (!side) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, rail = false, panicLeft = panicLeft, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, showWords = options.barWords)
    }
    if (side && !panicLeft) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, rail = true, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, showWords = options.barWords)
    if (beside) Column(Modifier.width(SIDE_PANEL_WIDTH.dp).fillMaxHeight().background(Midnight.surface1, Shapes.l).padding(Space.x3)) {
        Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            if (hasChat) Chip("Chat", panel == SidePanel.Chat) { panel = SidePanel.Chat }
            Chip("Work", panel == SidePanel.Work) { panel = SidePanel.Work }
        }
        if (panel == SidePanel.Chat) {
            ChatPage(
                chat, mentionNames(deck.twitch, deck.youtube, deck.kick), chatPinned, chatHidden,
                onChatPin, onChatHide, onChatUndoHide, Modifier.weight(1f).padding(top = Space.x2), onChatMark,
            )
        } else {
            FocusPage(focus, clock, focusAsk, onFocus, onFocusBreak, onFocusStop, Modifier.weight(1f).padding(top = Space.x2), signFollows, onSignFollows)
            BasicText(t("Desk sign") + " · " + t("on your desk sign phone"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
            Row(Modifier.padding(top = Space.x1).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                DESK_SIGNS.forEach { sign -> Chip(sign, false) { onPutUpSign(sign) } }
            }
            val calls = callKeys(deck)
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
                                    if (key.hold) Modifier.pointerInput(key.id) { detectTapGestures(onLongPress = { press(key) }) }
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
            }
        }
    }
    }
    }
    sliderKey?.let { key ->
        BottomSheet(key.label, onClose = { sliderKey = null }) {
            val level = sliderLevel(key, state)
            if (level == null) {
                BasicText(t("OBS is closed"), modifier = Modifier.padding(vertical = Space.x4), style = TextRole.label)
            } else {
                LevelRow(level, onVolume, onMute, dialStep.step, onTick)
            }
        }
    }
    if (showLook) BottomSheet(
        t("Settings"),
        onClose = { showLook = false },
        // One tab at a time (plan 5.13), not one long scroll
        header = {
            SheetTabs(SETTINGS_TABS, settingsTab) { settingsTab = it }
        },
    ) {
        // In sections (plan 5.9): Material 3's sheet with section headers, the common ones first
        val strip = pcTabs(deck, deck.pages, hasChat && !besideNow)
        @Composable
        fun Label(words: String) = BasicText(t(words), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
        @Composable
        fun Switch(words: String, on: Boolean, change: (Boolean) -> Unit) = SwitchRow(words, on, onChange = change)
        @Composable
        fun Chips(content: @Composable () -> Unit) =
            Row(Modifier.padding(top = Space.x1, bottom = Space.x3).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) { content() }

        if (settingsTab == "Look") {
        LookSection("Colours", first = true)
        Label("Light or dark: System follows the phone")
        Chips { Theme.entries.forEach { each -> Chip(each.words, each == options.theme) { onOptions(options.copy(theme = each)) } } }

        LookSection("Keys")
        Label("Key size")
        Chips { KeySize.entries.forEach { size -> Chip(size.words, size == keySize) { onKeySize(size) } } }
        Switch("Show words on keys and the bar", options.barWords) { onOptions(options.copy(barWords = it)) }

        LookSection("Text and language")
        Label("Text size")
        StepSlider(TEXT_SIZES, textSize, "Text size", { size -> textSizeWords(size) }, onTextSize)
        BasicText(textSizeWords(textSize), style = TextRole.caption)
        Label("Language")
        Chips { Language.entries.forEach { each -> Chip(each.words, each == language, own = true) { onLanguage(each) } } }
        }
        if (settingsTab == "Dock") {
        LookSection("Dock", first = true)
        Label("Where Panic and the dock sit when the phone is on its side")
        Chips {
            Chip("Left", panicLeft) { onPanicLeft(true) }
            Chip("Right", !panicLeft) { onPanicLeft(false) }
        }
        Label("Bar keys on this phone (up to 2)")
        BarEditor(deck, pageLayout, onPageLayout)
        Label("Tools in the dock (up to 2)")
        Chips {
            DOCK_TOOLS.forEach { tool ->
                Chip(DOCK_TOOL_WORDS.getValue(tool), tool in options.dockTools) { onOptions(toggleDockTool(options, tool)) }
            }
        }

        }
        if (settingsTab == "Screen") {
        LookSection("Screen", first = true)
        Switch("Full screen (swipe from the edge to see the phone's bars)", options.hideBars) { onOptions(options.copy(hideBars = it)) }
        Switch("Lock to upright", options.upright) { onOptions(options.copy(upright = it)) }
        Label("Keep the screen on")
        Chips { ScreenOn.entries.forEach { each -> Chip(each.words, each == options.screenOn) { onOptions(options.copy(screenOn = each)) } } }
        Switch("Dim after a minute without a tap", options.dim) { onOptions(options.copy(dim = it)) }
        Label("Effects: Auto picks Light on a slow phone")
        Chips { Effects.entries.forEach { each -> Chip(each.words, each == effects) { onEffects(each) } } }

        }
        if (settingsTab == "While live") {
        LookSection("While live", first = true)
        Switch("Buzz when a tap works", options.buzz) { onOptions(options.copy(buzz = it)) }
        Switch("Hold pop-ups while live", options.holdPopups) { onOptions(options.copy(holdPopups = it)) }
        Switch("Scene pictures on Preview", options.scenePictures) { onOptions(options.copy(scenePictures = it)) }
        Switch("Live levels in Mic Guard's warning", options.liveLevels) { onOptions(options.copy(liveLevels = it)) }
        val scenes = deck.pages.flatMap { it.keys }.mapNotNull { it.scene }.distinct()
        if (scenes.isNotEmpty()) {
            Label("Tally light: this phone shows whether this scene is on air, ready or recording")
            PillTabs(listOf("Off") + scenes.take(4), tallyScene ?: "Off", Modifier.padding(top = Space.x1), own = { it != "Off" }) {
                onTallyScene(if (it == "Off") null else it)
            }
        }
        Label("Desk sign: this phone tells the room whether to come in")
        PillTabs(DESK_SIGNS.toList(), null, Modifier.padding(top = Space.x1)) { onDeskSign(it) }

        }
        if (settingsTab == "This phone") {
        LookSection("This phone", first = true)
        ThisPhone(phoneName, onRename, onUnpair)
        // About (plan 6.82): the version to quote in a bug report, and the sign-off
        val about = LocalAbout.current
        if (about.version.isNotEmpty()) {
            BasicText(t("About"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
            androidx.compose.foundation.text.selection.SelectionContainer {
                BasicText(about.name + " " + about.version, style = TextRole.bodyL)
            }
            BasicText(signOff(about.publisher), modifier = Modifier.padding(top = Space.x1), style = TextRole.mutedL)
            // This phone's own log, for a report (plan 6.74): shared only when you choose
            Row(Modifier.padding(top = Space.x3)) { Chip("Share this phone's log", false) { about.onShareLog() } }
        }
        }
    }
    }
    }
}

/** A tool in the one row: its icon alone, its name for screen readers; chosen is a fill and an edge. */
@Composable
private fun ToolChip(icon: String, words: String, chosen: Boolean, onClick: () -> Unit) {
    val said = t(words)
    // A long press shows its name for a moment (plan 4.9), as Android does for icon buttons
    var tip by remember { mutableStateOf(false) }
    LaunchedEffect(tip) {
        if (tip) {
            kotlinx.coroutines.delay(1500)
            tip = false
        }
    }
    Box(
        Modifier
            .size(44.dp)
            .background(if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .then(if (chosen) Modifier.border(1.dp, Midnight.line2, Shapes.s) else Modifier)
            .combinedClickable(role = Role.Button, onLongClick = { tip = true }, onClick = onClick)
            .semantics { contentDescription = said; selected = chosen },
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, if (chosen) Midnight.text else Midnight.text2, 20.dp)
        if (tip) TipPopup(said)
    }
}

/** A deck in the one row: its name, with a small deck mark so it reads apart from the pages. */
@Composable
private fun DeckChip(name: String, chosen: Boolean, icon: String = "", onClick: () -> Unit) {
    Row(
        Modifier
            .heightIn(min = 44.dp)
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
private fun PageDots(names: List<String>, current: Int, onPick: (Int) -> Unit) {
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
                .semantics { contentDescription = said }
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
private fun LoopRow(modifier: Modifier, content: @Composable () -> Unit) {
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
                // Keep to the middle copy: a lap either way lands on the same chips
                LaunchedEffect(lap) {
                    androidx.compose.runtime.snapshotFlow { scroll.value }.collect { at ->
                        if (at < lap / 2) scroll.dispatchRawDelta(lap.toFloat())
                        else if (at > lap * 3 / 2) scroll.dispatchRawDelta(-lap.toFloat())
                    }
                }
                Row(Modifier.horizontalScroll(scroll), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
                    Row(Modifier.clearAndSetSemantics {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                    Row(Modifier.clearAndSetSemantics {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) { content() }
                }
            }
        }.map { it.measure(constraints.copy(minWidth = 0)) }
        val w = shown.maxOfOrNull { it.width } ?: 0
        val h = shown.maxOfOrNull { it.height } ?: 0
        layout(w, h) { shown.forEach { it.place(0, 0) } }
    }
}

/** The gap between the row's groups: a short line. */
@Composable
private fun RowGap() = Box(Modifier.size(width = 1.dp, height = 24.dp).background(Midnight.line2))

/** One tab of the strip: Sounds and Chat carry their icon, so they read apart from pages. */
@Composable
private fun TabChip(tab: Tab, chosen: Boolean, onClick: () -> Unit) {
    val name = tabName(tab)
    Row(
        Modifier
            .heightIn(min = 44.dp)
            .background(if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .then(if (chosen) Modifier.border(1.dp, Midnight.line2, Shapes.s) else Modifier)
            .clickable(role = Role.Tab, onClick = onClick)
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
                .clickable(role = Role.Button, onClickLabel = closeWords, onClick = onClose),
        )
        Column(
            Modifier.align(Alignment.BottomCenter).fillMaxWidth()
                .graphicsLayer { alpha = shown.value; translationY = (1f - shown.value) * rise }
                .widthIn(max = 640.dp)
                .heightIn(max = tall)
                .background(Midnight.surface2, RoundedCornerShape(topStart = Radius.l, topEnd = Radius.l))
                // Taps on the sheet itself stay on the sheet
                .pointerInput(Unit) { detectTapGestures { } }
                // The phone's bars only below and beside: the sheet starts low on the
                // screen, so the status bar's room on top was an empty band (plan 6.44)
                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal))
                .padding(horizontal = Space.x4),
        ) {
            Box(Modifier.align(Alignment.CenterHorizontally).padding(top = Space.x3).size(width = 36.dp, height = 4.dp).background(Midnight.line2, RoundedCornerShape(2.dp)))
            Row(Modifier.padding(top = Space.x1), verticalAlignment = Alignment.CenterVertically) {
                BasicText(title, modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.subtitle, fontWeight = FontWeight.SemiBold))
                Box(
                    Modifier.size(48.dp).clickable(role = Role.Button, onClick = onClose).semantics { contentDescription = closeWords },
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
enum class SidePanel { Chat, Work }

const val SIDE_PANEL_WIDTH = 300

/** A tablet 900 wide or more has room for a panel beside the keys. */
fun hasSidePanel(width: Int): Boolean = width >= 900

/** Tablets: 5 columns from 600 wide, 6 (beside the panel) from 900, at Large and Medium; Small and List keep their own. */
fun tabletColumns(width: Int, size: KeySize): Int? = when {
    size != KeySize.Large && size != KeySize.Medium -> null
    width >= 900 -> 6
    width >= 600 -> 5
    else -> null
}

/** Keys across on its side (owner, 11 Dec): six square keys share the width. */
const val SIDE_ACROSS = 6

/** On its side: six square keys share the width, never under 56 dp. */
fun sideKey(width: Int): Int = maxOf(56, (width - (SIDE_ACROSS - 1) * KEY_GAP) / SIDE_ACROSS)

/**
 * A phone upright (plan 5.6): three keys across at Large and Medium, two only when three
 * would be narrower than 96 dp; four at Small (three under 56 dp); List keeps its rows. `width` is inside the margins.
 */
fun phoneColumns(width: Int, size: KeySize): Int? = when {
    width >= 600 || size == KeySize.List -> null
    size == KeySize.Small -> if ((width - 3 * KEY_GAP) / 4 >= 56) 4 else 3
    (width - 2 * KEY_GAP) / 3 >= 96 -> 3
    else -> 2
}

/** On its side: wider than tall, and short enough that the bar would eat the keys. */
fun onItsSide(width: Int, height: Int): Boolean = width > height && height < 600

/** Each dock tool's name in Look. */
val DOCK_TOOL_WORDS = mapOf(
    "sounds" to "Sounds", "chat" to "Chat", "preview" to "Preview",
    "plan" to "Plan", "focus" to "Focus", "levels" to "Levels", "lock" to "Lock the deck",
)

/** One of the dock's buttons: its share, and how to draw it at a size. */
private typealias DockButton = Pair<Float, @Composable (Modifier) -> Unit>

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
private fun BottomBar(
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
    showWords: Boolean = false,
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
            add(1f to { m -> BarButton(said, if (micMuted) "soundOff" else "mic", if (micMuted) Midnight.liveLine else Midnight.surface2, Midnight.text, m, onMic, showWords = showWords) })
        }
    }
    val pinned = pins.map { key ->
        val (words, _) = keyState(key, state)
        val said = listOf(key.label, t(words)).filter { it.isNotEmpty() }.joinToString(", ")
        1f to @Composable { m: Modifier -> BarButton(key.label, key.icon.ifEmpty { "app" }, Midnight.surface2, keyColour(key.color) ?: Midnight.text, m, { onPress(key) }, said, showWords) }
    }
    val toolButtons = tools.map { tool ->
        val said = tool.words + if (tool.open) ", " + t("open") else ""
        1f to @Composable { m: Modifier -> BarButton(tool.words, tool.icon, if (tool.open) Midnight.surface3 else Midnight.surface2, Midnight.text, m, tool.onClick, said, showWords) }
    }
    val tail = buildList<DockButton> {
        if (canUndo) add(1f to { m -> BarButton(t("Undo"), "undo", Midnight.surface3, Midnight.text, m, onUndo, t("Undo Panic"), showWords) })
        if (deck.hasPanic) {
            add(2f to { m -> BarButton(t("Panic"), "eyeOff", Midnight.live, Color.White, m, onPanic, t("Panic: hide the stream"), showWords) })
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
    val usual = if (showWords) 64 else 52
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
private fun BarButton(
    words: String,
    icon: String,
    back: Color,
    front: Color,
    modifier: Modifier,
    onClick: () -> Unit,
    said: String = words,
    showWords: Boolean = false,
) {
    // A long press shows its name for a moment (plan 5.21), as the deck's tool row does
    var tip by remember { mutableStateOf(false) }
    LaunchedEffect(tip) {
        if (tip) {
            kotlinx.coroutines.delay(1500)
            tip = false
        }
    }
    Column(
        modifier
            .background(back, nested(Radius.l, Space.x2))
            .combinedClickable(role = Role.Button, onLongClick = { tip = true }, onClick = onClick)
            .semantics { contentDescription = said }
            .padding(horizontal = Space.x2, vertical = Space.x2),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Icon(icon, front, if (showWords) 20.dp else 24.dp)
        if (showWords) BasicText(words, maxLines = 1, overflow = TextOverflow.Ellipsis, style = TextStyle(fontFamily = AppFonts.sans, color = front, fontSize = Type.caption, fontWeight = FontWeight.SemiBold))
        if (tip) TipPopup(words)
    }
}

/** One of OBS's two sounds the phone can set: the mic and desktop audio. */
/** The slider key's kind: its sound's volume on the key, a slider when tapped (plan 6.50). */
const val SLIDER_KIND = "volume.slider"

/**
 * A slider key's sound as the PC says (its keyWords), or null while OBS hasn't said.
 * Its "which" names the key, so the PC sets only that key's own sound.
 */
fun sliderLevel(key: Key, state: JsonObject?): LevelView? {
    val said = (state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject ?: return null
    val volume = (said["level"] as? JsonPrimitive)?.intOrNull ?: return null
    val muted = (said["muted"] as? JsonPrimitive)?.booleanOrNull == true
    return LevelView("key:${key.id}", key.source ?: key.label, muted, volume)
}

data class LevelView(val which: String, val name: String, val muted: Boolean, val volume: Int)

fun levelsOf(state: JsonObject?): List<LevelView> =
    (state?.get("levels") as? kotlinx.serialization.json.JsonArray).orEmpty().mapNotNull { item ->
        val level = item as? JsonObject ?: return@mapNotNull null
        val which = (level["which"] as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
        LevelView(
            which,
            (level["name"] as? JsonPrimitive)?.contentOrNull.orEmpty(),
            (level["muted"] as? JsonPrimitive)?.booleanOrNull == true,
            (level["volume"] as? JsonPrimitive)?.contentOrNull?.toIntOrNull() ?: 0,
        )
    }

/** Settings' tabs on the phone (plan 5.13), the common ones first. */
private val SETTINGS_TABS = listOf("Look", "Dock", "Screen", "While live", "This phone")


/**
 * Folder tabs (owner, 12 Dec, with a picture): the open tab is a raised card in the
 * sheet's own colour, joined to the page under it, with a bar under its name; the others
 * sit on a darker strip behind it. Pills stay for real choices (tally light, desk sign).
 */
@Composable
private fun SheetTabs(options: List<String>, chosen: String, onPick: (String) -> Unit) {
    val corner = 16.dp
    Row(
        Modifier
            .padding(bottom = Space.x3)
            .fillMaxWidth()
            .background(Midnight.surface1, RoundedCornerShape(topStart = corner, topEnd = corner))
            .horizontalScroll(rememberScrollState()),
    ) {
        options.forEach { option ->
            val on = option == chosen
            Column(
                Modifier
                    .width(androidx.compose.foundation.layout.IntrinsicSize.Max)
                    .heightIn(min = 52.dp)
                    .background(if (on) Midnight.surface2 else Color.Transparent, RoundedCornerShape(topStart = corner, topEnd = corner))
                    .clickable(role = Role.Tab, onClick = { onPick(option) })
                    .semantics { selected = on },
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                BasicText(
                    t(option),
                    maxLines = 1,
                    modifier = Modifier.padding(start = Space.x5, end = Space.x5, top = Space.x4, bottom = Space.x2),
                    style = TextStyle(fontFamily = AppFonts.sans, color = if (on) Midnight.text else Midnight.text2, fontSize = Type.body, fontWeight = if (on) FontWeight.Bold else FontWeight.Medium),
                )
                Box(
                    Modifier
                        .padding(horizontal = Space.x4)
                        .fillMaxWidth()
                        .height(3.dp)
                        .background(if (on) Midnight.text else Color.Transparent, RoundedCornerShape(2.dp)),
                )
                Box(Modifier.height(6.dp))
            }
        }
    }
}

/** A section of the Look sheet (plan 5.9): a line, then its name, so the groups read apart. */
@Composable
private fun LookSection(words: String, first: Boolean = false) {
    if (!first) Box(Modifier.padding(top = Space.x7).fillMaxWidth().height(1.dp).background(Midnight.line2))
    BasicText(
        t(words),
        modifier = Modifier.padding(top = if (first) Space.x2 else Space.x5).semantics { heading() },
        style = TextRole.heading,
    )
}

/** Look's last part: this phone's name on the PC, and unpairing (module 55). */
@Composable
private fun ThisPhone(
    phoneName: String,
    onRename: (String) -> Unit,
    onUnpair: () -> Unit,
) {
    BasicText(t("This phone's name on the PC"), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
    var name by remember(phoneName) { mutableStateOf(phoneName) }
    Row(Modifier.padding(top = Space.x1), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
        // A box people can see (plan 4.21): an edge that shows, the accent edge while typing
        val typing = remember { androidx.compose.foundation.interaction.MutableInteractionSource() }
        val focused by typing.collectIsFocusedAsState()
        androidx.compose.foundation.text.BasicTextField(
            name,
            { name = it.take(40) },
            interactionSource = typing,
            modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                .background(Midnight.surface2, Shapes.s)
                .border(if (focused) 2.dp else 1.dp, if (focused) Midnight.accent else Midnight.line2, Shapes.s)
                .padding(Space.x3),
            singleLine = true,
            textStyle = TextRole.bodyL,
            cursorBrush = androidx.compose.ui.graphics.SolidColor(Midnight.accent),
        )
        val typed = phoneNameToSend(name)
        if (typed != null && typed != phoneName) Chip("Rename", true) { onRename(typed) }
    }
    var asking by remember { mutableStateOf(false) }
    Row(Modifier.padding(top = Space.x2), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
        if (!asking) {
            Chip("Unpair this phone", false) { asking = true }
        } else {
            BasicText(t("Unpair? You'll scan the QR code again to use it."), modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.liveText, fontSize = Type.label))
            Chip("Unpair", true) { asking = false; onUnpair() }
            Chip("Cancel", false) { asking = false }
        }
    }
}

/**
 * Choices in one dark pill track (owner's tab samples, 11 Dec): the chosen one filled with
 * the accent and ticked (plan 5.21: a fill that reads 3 to 1 on the track, and a tick, so
 * never colour alone), the rest dim words with no box of their own. Each is a 44 dp
 * target; the track scrolls.
 */
@Composable
private fun PillTabs(
    options: kotlin.collections.List<String>,
    chosen: String?,
    modifier: Modifier = Modifier,
    own: (String) -> Boolean = { false },
    onPick: (String) -> Unit,
) {
    Row(
        modifier
            .background(Midnight.surface1, CircleShape)
            .border(1.dp, Midnight.line2, CircleShape)
            .padding(Space.x1)
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(Space.x1),
    ) {
        options.forEach { option ->
            val on = option == chosen
            val words = if (own(option)) option else t(option)
            Column(
                Modifier
                    .heightIn(min = 44.dp)
                    .clip(CircleShape)
                    .background(if (on) Midnight.chosenFill else Color.Transparent)
                    .clickable(role = Role.Tab, onClick = { onPick(option) })
                    .semantics { selected = on }
                    .padding(horizontal = Space.x4, vertical = Space.x2),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x1)) {
                    if (on) Icon("check", Midnight.onChosen, 16.dp)
                    BasicText(words, maxLines = 1, style = TextStyle(fontFamily = AppFonts.sans, color = if (on) Midnight.onChosen else Midnight.text2, fontSize = Type.body, fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal))
                }
            }
        }
    }
}

/** A button chip; `ticked` makes it one of a set to pick from, the chosen one filled and ticked (plan 5.21). */
@Composable
private fun Chip(words: String, chosen: Boolean, own: Boolean = false, ticked: Boolean = false, onClick: () -> Unit) {
    val picked = ticked && chosen
    Row(
        Modifier
            .heightIn(min = 44.dp)
            .background(if (picked) Midnight.chosenFill else if (chosen) Midnight.surface3 else Midnight.surface1, Shapes.s)
            .clickable(role = if (ticked) Role.RadioButton else Role.Button, onClick = onClick)
            .then(if (ticked) Modifier.semantics { selected = chosen } else Modifier)
            .padding(horizontal = Space.x4, vertical = Space.x3),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x1),
    ) {
        if (picked) Icon("check", Midnight.onChosen, 16.dp)
        BasicText(
            if (own) words else t(words),
            style = TextStyle(fontFamily = AppFonts.sans, color = if (picked) Midnight.onChosen else if (chosen) Midnight.text else Midnight.text2, fontSize = Type.body, fontWeight = if (picked) FontWeight.SemiBold else FontWeight.Normal),
        )
    }
}

/** A sound's volume in steps of 10, and its mute, in words: OBS's confirmed values only. */
@Composable
private fun LevelRow(level: LevelView, onVolume: (String, Int) -> Unit, onMute: (String, Boolean) -> Unit, step: Int = 10, onTick: () -> Unit = {}) {
    // One card per sound (plan 5.7): its name and level on one line, then the dial between
    // − and +, and Mute; every button a raised 44 dp square or pill
    Column(Modifier.fillMaxWidth().padding(top = Space.x3).background(Midnight.surface1, Shapes.m).padding(Space.x4)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            BasicText(
                level.name,
                maxLines = 1,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
                style = TextRole.heading,
            )
            BasicText(
                if (level.muted) t("Muted") else "${level.volume}%",
                style = TextStyle(fontFamily = AppFonts.sans, color = if (level.muted) Midnight.liveText else Midnight.text2, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold),
            )
        }
        Row(Modifier.padding(top = Space.x3), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            SquareButton("−", "Quieter", { onVolume(level.which, (level.volume - step).coerceAtLeast(0)) })
            Dial(level.volume, step, level.name, onTick, { onVolume(level.which, it) }, Modifier.weight(1f))
            SquareButton("+", "Louder", { onVolume(level.which, (level.volume + step).coerceAtMost(100)) })
        }
        BasicText(
            t(if (level.muted) "Unmute" else "Mute"),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.SemiBold, textAlign = androidx.compose.ui.text.style.TextAlign.Center),
            modifier = Modifier
                .padding(top = Space.x2)
                .fillMaxWidth()
                .heightIn(min = TapTarget)
                .background(if (level.muted) Midnight.liveLine else Midnight.surface3, Shapes.s)
                .clickable(role = Role.Button) { onMute(level.which, !level.muted) }
                .padding(vertical = Space.x3),
        )
    }
}

@Composable
internal fun KeyTile(
    key: Key,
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
    val (words, tone) = if (waiting != null) {
        waiting to when (waiting) {
            "Didn't work" -> Tone.Off
            "Done" -> Tone.Ok
            else -> Tone.Neutral
        }
    } else if (isNumberKey(key.kind) && (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected") {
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
            kotlinx.coroutines.delay(2500)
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
    val slotSaid = slotWords(key)
    val pressed by touch.collectIsPressedAsState()
    val dip by androidx.compose.animation.core.animateFloatAsState(if ((pressed || touching) && LocalEffects.current) 0.96f else 1f)
    // Only keys with another job wait to see a second tap; every other key answers at once
    val slotted = key.longPress != null || key.doubleTap != null
    val talkStart = t("Start talking")
    val talkStop = t("Stop talking")
    val press = if (key.kind == dev.projectcontrol.deck.model.PUSH_TO_TALK) {
        // Down turns the mic on, up mutes it; a screen reader gets the two as actions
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
                    onTap = if (key.hold) ({ holdTip = true }) else ({ onPress(key) }),
                    onLongPress = when {
                        key.hold -> ({ onPress(key) })
                        key.longPress != null -> ({ onSlot(key, LONG_PRESS) })
                        else -> null
                    },
                    onDoubleTap = if (key.doubleTap != null) ({ onSlot(key, DOUBLE_TAP) }) else null,
                )
            }
            .semantics {
                if (key.longPress != null) onLongClick(label = key.longPress) { onSlot(key, LONG_PRESS); true }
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
        ) { onPress(key) }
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
    val shape = Shapes.l
    val fill = keyFill(style, keyColour(key.color))
    val frame = when {
        tone == Tone.Live -> Midnight.live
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
            .graphicsLayer { scaleX = dip; scaleY = dip }
            .background(fill, shape)
            .border(if (tone == Tone.Live) 2.dp else 1.dp, frame, shape)
            .then(
                if (hidden) Modifier.clearAndSetSemantics {}
                else Modifier.semantics { contentDescription = listOf(key.label, said, slotSaid).filter { it.isNotEmpty() }.joinToString(", ") },
            )
            .then(press)
            .padding(if (height < 96) 6.dp else 10.dp),
    ) {
        // The state, top right, only when it means something (plan 5.14), and never colour
        // alone: live a filled red dot inside the red frame; on a green disc with a tick; a
        // scene OBS doesn't have, a warning sign. Plain and off keys show nothing (screen
        // readers still hear it)
        val corner = Modifier.align(Alignment.TopEnd)
        when {
            tone == Tone.Live -> Box(corner.size(10.dp).background(Midnight.live, CircleShape))
            tone == Tone.Ok -> Box(corner.size(16.dp).background(Midnight.ok, CircleShape), contentAlignment = Alignment.Center) {
                Icon("check", Color(0xFF0A0912), 12.dp)
            }
            words == dev.projectcontrol.deck.model.SCENE_MISSING -> Icon("alert", Midnight.liveText, 16.dp, corner)
            else -> {}
        }
        if (key.hold) Icon("hand", Midnight.text3, 14.dp, Modifier.align(Alignment.TopStart))
        Column(
            Modifier.align(Alignment.Center).fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            // A key whose icon says it all shows it alone, a size up (plan 5.6)
            val alone = key.iconOnly && key.icon.isNotEmpty() && !showWords && !wordsHere && !list
            if (!scene && (key.icon.isNotEmpty() || key.color.isNotEmpty())) {
                // An app's own logo (plan 7.2) shows bigger than a line icon: it is the whole key
                val logo = alone && key.icon.startsWith("picture:")
                val size = when {
                    logo -> if (height >= 96) 52.dp else 36.dp
                    alone -> if (height >= 96) 36.dp else 26.dp
                    else -> if (height >= 96) 28.dp else 20.dp
                }
                Icon(key.icon.ifEmpty { "app" }, keyColour(key.color) ?: Midnight.text, size)
            }
            if (!alone) KeyLabel(key.label, centred = true, strong = scene, small = height < 96)
            if (wordsHere) BasicText(
                said, maxLines = 1, overflow = TextOverflow.Ellipsis,
                style = if (big) TextRole.headingS else TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.caption, textAlign = androidx.compose.ui.text.style.TextAlign.Center),
            )
        }
        if (about) TipPopup(keyAbout(key))
        if (holdTip) TipPopup(holdTipWords)
    }
}

/** What a plain tap on a hold key says (plan 5.21). */
const val HOLD_TIP = "Press and hold this key to use it"

/** A name like "Mic/Aux" stays on one line (plan 5.21): no break after a slash. */
fun keepTogether(label: String): String = label.replace("/", "/\u2060")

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

/** A key's face in the style the PC picked; sound keys wear it too (plan 6.43). */
internal fun keyFill(style: String, own: Color?): Brush = when (style) {
    "outline" -> SolidColor(Color.Transparent)
    "solid" -> SolidColor(Midnight.surface2)
    else -> if (own != null) {
        Brush.linearGradient(listOf(lerp(Midnight.surface2, own, 0.26f), lerp(Midnight.surface2, own, 0.06f)))
    } else {
        Brush.verticalGradient(listOf(lerp(Midnight.surface2, Color.White, 0.07f), Midnight.surface2))
    }
}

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
        if (onMeantIt != null) answers += t("I meant it") to onMeantIt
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
private fun VoiceMeter(db: Float) {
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
private fun AlertButton(words: String, background: Color, onClick: () -> Unit, modifier: Modifier = Modifier) {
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

@Composable
private fun SoundTile(name: String, status: String?, height: Int, onPlay: () -> Unit) {
    // A sound key looks like a scene key (owner, 11 Dec): the same square, face and name;
    // playing, a filled green dot top right, as an on key (never colour alone: TalkBack and
    // the words under the name say it)
    val said = listOfNotNull("Play $name", status?.let { t(it) }).joinToString(", ")
    val style = Midnight.keyStyle
    val shape = Shapes.l
    Box(
        Modifier
            .heightIn(min = height.dp)
            .fillMaxWidth()
            .background(keyFill(style, null), shape)
            // A ring round the key while its sound plays (plan 5.17), with the dot and Playing
            .border(if (status == "Playing") 2.dp else 1.dp, if (status == "Playing") Midnight.ok else if (style == "outline") Midnight.line2 else Color.Transparent, shape)
            .semantics { contentDescription = said }
            .clickable(role = Role.Button, onClick = onPlay)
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
private fun slotWords(key: Key): String = listOfNotNull(
    key.longPress?.let { t("Long press") + ": " + it },
    key.doubleTap?.let { t("Two taps") + ": " + it },
    key.shift?.let { t("Shift") + ": " + it },
).joinToString(", ")

/**
 * A key's label: 16 sp, two lines at most. A word too long for the key ("Gameplay" on a
 * narrow phone) makes the label smaller, down to 11 sp, rather than break inside the word.
 */
@Composable
private fun KeyLabel(label: String, centred: Boolean = false, strong: Boolean = false, small: Boolean = false) {
    // Small keys (the phone's default, owner 10 December 2026) start at 13 sp and may go to
    // 12, never smaller (plan 6.48): Material 3's smallest reading size is 11 sp, and a key
    // is read at arm's length while live. A longer name ends in "…" and TalkBack says it whole
    // A label of only dashes is a divider (plan 5.15), drawn as a line, not "------…"
    if (isDividerLabel(label)) {
        Box(Modifier.fillMaxWidth(0.6f).height(2.dp).background(Midnight.line2, CircleShape))
        return
    }
    val base = if (small) 13f else 16f
    val least = if (small) 12f else 13f
    androidx.compose.foundation.layout.BoxWithConstraints(contentAlignment = if (centred) Alignment.Center else Alignment.TopStart) {
        val measurer = androidx.compose.ui.text.rememberTextMeasurer()
        val style = TextStyle(fontFamily = AppFonts.sans,
            color = Midnight.text,
            fontSize = base.sp,
            fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Medium,
            textAlign = if (centred) androidx.compose.ui.text.style.TextAlign.Center else androidx.compose.ui.text.style.TextAlign.Start,
        )
        val room = constraints.maxWidth
        val (size, fits) = remember(label, room) {
            val longest = label.split(' ').maxByOrNull { it.length }.orEmpty()
            val wide = measurer.measure(longest, style, maxLines = 1, softWrap = false).size.width
            val needed = if (wide <= room || wide == 0) base else base * room / wide
            needed.coerceAtLeast(least) to (needed >= least)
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
