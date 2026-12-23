// The phone's Deck: the keys as the PC sends them, each saying what OBS confirmed, and
// Panic always at the bottom. Keys are at least 96 dp tall, words always say the state
// (never colour alone), and a key that ends a stream must be held (CLAUDE.md).
package dev.projectcontrol.deck.ui

import androidx.compose.ui.platform.testTag

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.keysFor
import dev.projectcontrol.deck.model.SHIFT
import dev.projectcontrol.deck.model.shifted
import dev.projectcontrol.deck.model.showsOn
import dev.projectcontrol.deck.model.Key
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.contentOrNull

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
    /** Warnings now, by kind, in the PC's words: Mic Guard's ("mic_guard", "silent_mic")
     *  and the stream's health ("stream_dropped", "stream_speed", "stream_reconnecting"). */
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
    onStep: (String, Int) -> Unit = { _, _ -> },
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
    /** Draw a giveaway winner on the PC (plan 7.8), from a held press in Chat. */
    onGiveawayDraw: () -> Unit = {},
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
    /** What Panic hid that nothing has brought back, once its sheet is closed, and Show. */
    panicHidden: kotlin.collections.List<PanicItem> = emptyList(),
    onPanicHidden: () -> Unit = {},
    /** Clock or Helper, the PC's whole-screen jobs; Deck goes back to the keys. */
    jobScreen: String? = null,
    onJobScreen: (String?) -> Unit = {},
    /** The page open at first: "plan", "focus", "sounds", "look" or "levels" (the website's pictures). */
    opensOn: String? = null,
    /** Where you are on the deck, kept while Panic's sheet or the check is over it. */
    place: DeckPlace = remember { DeckPlace() },
) {
    LaunchedEffect(Unit) { place.opensOn(opensOn) }
    // One tool at a time (hand test, 23 Dec): opening one closes the other, and a page's
    // tab closes them all, so nothing is left over the keys
    val tool = place.tool ?: opensOn.takeIf { !place.opened && it in PAGE_TOOLS }
    val showChat = tool == "chat"
    val showPlan = tool == "plan"
    val showFocus = tool == "focus"
    val showSounds = tool == "sounds"
    val showLevels = tool == "levels"
    val showStats = tool == "stats"
    val open: (String?) -> Unit = { next -> place.open(next); if (previewOpen) onPreview(false) }
    val toggle: (String) -> Unit = { each -> open(if (tool == each) null else each) }
    val togglePreview = { val was = previewOpen; place.open(null); onPreview(!was) }
    // The PC gave this phone a job: chat opens for Chat and closes for the others, once
    // (it can still be opened or closed here)
    androidx.compose.runtime.LaunchedEffect(jobChat) {
        jobChat?.let { if (it) open("chat") else if (showChat) open(null); onJobChatTaken() }
    }
    // Done? takes the deck's place: Preview's pictures stop, as when its page closes
    LaunchedEffect(focusAsk) { if (focusAsk && previewOpen) onPreview(false) }
    if (deskSign != null) {
        DeskSign(deskSign, onDeskSign)
        return
    }
    if (tallyScene != null) { TallyScreen(tallyScene, tallyState(tallyScene, state, linked = true)) { onTallyScene(null) }; return }
    if (jobScreen == "talk") { TalkScreen { onJobScreen(null) }; return }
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
    var showLook by remember { mutableStateOf(opensOn == "look") }
    // Find a key (flow review item 46), and the page it opens once one is picked
    var showFind by remember { mutableStateOf(false) }
    var findPage by remember { mutableStateOf<String?>(null) }
    var settingsTab by remember { mutableStateOf("Look") }
    // A slider key's sheet (plan 6.50): its sound's volume, as OBS confirmed it
    var sliderKey by remember { mutableStateOf<Key?>(null) }
    // Back closes what you opened, the top one first; a page this phone opens on stays
    val openedByYou = listOf(
        showLook to { showLook = false },
        showFind to { showFind = false },
        (sliderKey != null) to { sliderKey = null },
        (tool != null && tool != opensOn) to { open(null) },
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
    place.onDeck(deck)
    val folder = place.folder
    val press: (Key) -> Unit = { key ->
        when {
            key.kind == "group" -> place.enter(key)
            // A slider key opens its slider once the PC knows the volume; until then a
            // press answers why (OBS is closed)
            key.kind in SLIDER_KINDS && sliderLevel(key, state) != null -> sliderKey = key
            else -> onPress(key)
        }
        // The tour's first card waits for a real press (final design, onboarding 3)
        if (tourStep == 0) onTourNext()
    }
    val canUndo = (state?.get("canUndo") as? JsonPrimitive)?.booleanOrNull == true
    val pageIndex = place.page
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
    val hasChat = deck.twitch != null || deck.youtube != null || deck.kick != null
    androidx.compose.runtime.CompositionLocalProvider(LocalShowWords provides options.keyWords) {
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
    // Phone or tablet, for the keys kept off one of them on the PC (Show on)
    val screen = screenPlace(maxWidth.value.toInt(), maxHeight.value.toInt())
    // A tablet 900 wide or more keeps chat, or the work panel, beside the keys
    val wide = maxWidth.value.toInt()
    val beside = !side && hasSidePanel(wide)
    // On a tablet chat sits beside the keys, so it isn't a tab there
    val strip = pcTabs(deck, deck.pages, hasChat && !beside)
    // Live (owner's pick, 16 Dec): the stream's figures and health, while Streaming is on
    val livePanel = "streaming" !in deck.modulesOff
    var panel by remember(hasChat, livePanel) { mutableStateOf(firstPanel(hasChat, livePanel)) }
    val workBeside = beside && panel == SidePanel.Work
    // The dock's tools (plan 5.8): the pages the one row opens, one tap from the thumb
    val obsOpenNow = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
    // Pages come in the PC's order (owner, 11 Dec): arranging them is a PC job, not the phone's
    val tabsShown = strip.map { it.id }
    // Modules switched off on the PC (plan 6.35): Streaming's tools and Work's Focus hide
    var locked by remember { mutableStateOf(false) }
    val streamingOn = "streaming" !in deck.modulesOff
    // Show plan switched off on the PC (plan 6.108): its tool goes, and an open plan closes
    val planOn = streamingOn && "plan" !in deck.switchesOff
    LaunchedEffect(planOn) { if (!planOn && showPlan) open(null) }
    // The giveaway open on the PC, shown in Chat while its switch is on (plan 7.8)
    val giveaway = if (streamingOn && "giveaway" !in deck.switchesOff) dev.projectcontrol.deck.model.giveawayOf(state) else null
    val workOn = "work" !in deck.modulesOff
    val dockTools = options.dockTools.mapNotNull { tool ->
        when (tool) {
            "sounds" -> if (sounds.isEmpty() || SOUNDS_TAB !in tabsShown) null else DockTool("sound", t("Sounds"), showSounds) { toggle("sounds") }
            "chat" -> if (!hasChat || beside || CHAT_TAB !in tabsShown) null else DockTool("chat", t("Chat"), showChat) { toggle("chat") }
            "preview" -> if (!streamingOn || (!obsOpenNow && !previewOpen)) null else DockTool("eye", t("Preview"), previewOpen, togglePreview)
            "plan" -> if (!planOn) null else DockTool("list", t("Plan"), showPlan) { toggle("plan") }
            "focus" -> if (workBeside || !workOn) null else DockTool("hourglass", t("Focus"), showFocus) { toggle("focus") }
            "levels" -> if (!streamingOn || levelsOf(state).isEmpty()) null else DockTool("gauge", t("Levels"), showLevels) { toggle("levels") }
            "stats" -> if (!streamingOn) null else DockTool("chart", t("Stats"), showStats) { toggle("stats") }
            // Lock the deck (plan 5.18): keys ignore taps; Panic, the mic and Undo still work
            "lock" -> DockTool("lock", t("Lock the deck"), locked) { locked = true }
            else -> null
        }
    }
    // The open deck page, for its own bar pins (plan 6.61); a folder keeps its page's bar
    val barPage = if (folder == null) strip.filterIsInstance<Tab.OfPage>().map { it.page }.getOrNull(pageIndex) else null
    // A key picked in Find a key: its page (in its folder, if it's in one) opens
    LaunchedEffect(findPage, folder) {
        val wanted = findPage ?: return@LaunchedEffect
        val shown = folder?.pages ?: strip.filterIsInstance<Tab.OfPage>().map { it.page }
        place.page = shown.indexOfFirst { it.id == wanted }.coerceAtLeast(0)
        findPage = null
    }
    Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
    // On its side the dock is a rail: on the left when the person chose Panic on the left
    if (side && panicLeft) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, onSlot = onSlot, rail = true, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, face = options.barFace, panicFace = options.panicFace)
    Column(Modifier.weight(1f).fillMaxHeight()) {
        val inside = folder
        // The strip: pages with Sounds and Chat among them (a folder: only its pages)
        val tabs = if (inside != null) inside.pages.map { Tab.OfPage(it) } else strip
        val pages = tabs.filterIsInstance<Tab.OfPage>().map { it.page }
        val page = pages.getOrNull(pageIndex) ?: pages.firstOrNull()
        // A tool in the page's place (chat beside the keys isn't one)
        val chatShown = showChat && !beside
        val toolOver = previewOpen || (tool != null && !(showChat && beside) && !(showFocus && workBeside))
        // A page's tab, a dot or a swipe opens that page and closes any tool over it
        val goTo: (Tab) -> Unit = { tab ->
            open(when (tab.id) { CHAT_TAB -> "chat"; SOUNDS_TAB -> "sounds"; else -> null })
            if (tab is Tab.OfPage) place.page = pages.indexOf(tab.page).coerceAtLeast(0)
        }
        // The one row (plan 5.1): the tools as icons, then the pages, then the decks, each
        // group apart from the next; a folder shows only its pages
        val obsOpen = (state?.get("obs") as? JsonPrimitive)?.contentOrNull == "connected"
        val planWords = planRun?.let { leftWords(partLeft(plan, it, clock)) }
        val focusWords = focus?.let { leftWords(focusLeft(it, clock).coerceAtLeast(0)) } ?: if (focusAsk) t("Done?") else null
        val manyDecks = deck.decks.size > 1 && inside == null
        // The tools on the row (plan 6.25): where the PC put them. Those that need OBS stay
        // when it closes, so the pages' tabs don't move under a finger, and say why inside
        val withObs = (state?.get("usesObs") as? JsonPrimitive)?.booleanOrNull != false
        val toolChips: Map<String, @Composable () -> Unit> = if (inside != null) emptyMap() else buildMap {
            if (streamingOn && withObs) put("preview") { ToolChip("eye", "Preview", previewOpen, togglePreview) }
            if (planOn && planWords == null) put("plan") { ToolChip("list", "Plan", showPlan) { toggle("plan") } }
            if (workOn && focusWords == null && !workBeside) put("focus") { ToolChip("hourglass", "Focus", showFocus) { toggle("focus") } }
            if (streamingOn && withObs) put("levels") { ToolChip("gauge", "Levels", showLevels) { toggle("levels") } }
            if (streamingOn) put("stats") { ToolChip("chart", "Stats", showStats) { toggle("stats") } }
        }
        val row = if (inside != null) tabs.map { RowItem.OfTab(it) } else pcRow(deck, tabs) { it in toolChips }
        val tools = row.filterIsInstance<RowItem.Tool>()
        val hasRow = tools.isNotEmpty() || tabs.size > 1 || manyDecks
        val tabStrip: @Composable (Modifier) -> Unit = { modifier ->
            // The row in the PC's order (plan 6.25): pages, Sounds, Chat, the tools and lines
            // where Edit deck put them; the decks at the end
            LoopRow(modifier, chosen = tool ?: if (previewOpen) "preview" else page?.id) {
                // One page alone shows no tabs: only the tools, with lines only between things
                val drawn = tidyLines(if (tabs.size > 1) row else row.filter { it !is RowItem.OfTab })
                drawn.forEach { item ->
                    if (item is RowItem.Line) { RowGap(); return@forEach }
                    if (item is RowItem.Tool) { toolChips[item.name]?.invoke(); return@forEach }
                    val tab = (item as RowItem.OfTab).tab
                    val chosen = when (tab.id) {
                        CHAT_TAB -> chatShown
                        SOUNDS_TAB -> showSounds
                        // A tool open: that tool is chosen, not the page under it
                        else -> !toolOver && (tab as? Tab.OfPage)?.page == page
                    }
                    TabChip(tab, chosen) {
                        goTo(tab)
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
            DeckTitle(deck, state, note, side, if (side) Modifier.widthIn(max = 200.dp) else Modifier.weight(1f))
            if (inside == null) {
                val findWords = t("Find a key")
                Box(
                    Modifier.size(48.dp).clip(androidx.compose.foundation.shape.CircleShape)
                        .background(if (showFind) Midnight.surface3 else Color.Transparent)
                        .clickable(role = Role.Button) { showFind = true }
                        .semantics { contentDescription = findWords },
                    contentAlignment = Alignment.Center,
                ) { Icon("search", Midnight.text2, 22.dp) }
            }
            if (side && hasRow) tabStrip(Modifier.weight(1f))
            // A running plan or focus timer stays in sight: it's live
            if (planWords != null) Chip(planWords, showPlan, own = true) { toggle("plan") }
            if (focusWords != null && !workBeside) Chip(focusWords, showFocus, own = true) { toggle("focus") }
        }
        // Numbers are asked for only while a key showing one is on screen
        val focusHere = (showFocus || focusAsk) && !workBeside
        val wantNumbers = (showStats && !focusHere) || (beside && panel == SidePanel.Live && liveAny(state)) ||
            (!toolOver && !focusHere && wantsNumbers(page?.keys.orEmpty()))
        androidx.compose.runtime.DisposableEffect(wantNumbers) {
            onWantNumbers(wantNumbers)
            onDispose { onWantNumbers(false) }
        }
        if (inside != null) {
            Row(Modifier.padding(top = Space.x2), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                Chip("Back", false) { place.leave() }
                BasicText(inside.label, style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium))
            }
        }
        if (!side && hasRow) tabStrip(Modifier.padding(vertical = Space.x2))
        val hasShift = page?.keys.orEmpty().any { it.shift != null }
        if (!hasShift) shiftOn = false
        if (hasShift && !toolOver) {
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
        val tabHere = swipeTabs.indexOfFirst {
            when (it.id) {
                CHAT_TAB -> chatShown
                SOUNDS_TAB -> showSounds
                else -> !chatShown && !showSounds && (it as? Tab.OfPage)?.page == page
            }
        }.coerceAtLeast(0)
        val goToTab: (Int) -> Unit = { at -> swipeTabs.getOrNull(at)?.let(goTo) }
        val swipeable = swipeTabs.size > 1 && !focusHere && (!toolOver || chatShown || showSounds)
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
        // The stream's warnings hidden here come back only once they clear and come again
        var hiddenHealth by remember { mutableStateOf(emptySet<String>()) }
        androidx.compose.runtime.LaunchedEffect(alerts.keys) { hiddenHealth = hiddenHealth intersect alerts.keys }
        val healthShown = streamAlerts(alerts, hiddenHealth)
        val guardShown = guardAlerts(alerts)
        val covered = guardShown.isNotEmpty() || healthShown.isNotEmpty() || panicHidden.isNotEmpty()
        var coverBottom by remember { mutableStateOf(0f) }
        var coverHigh by remember { mutableIntStateOf(0) }
        Box(Modifier.weight(1f).testTag("deck-area")) {
        // The tour's first card rings the first key on the page, the one to try
        val ringed = if (tourStep == 0) deck.pages.getOrNull(pageIndex)?.keys?.firstOrNull { it.kind != "none" }?.id else null
        CompositionLocalProvider(LocalCoverBottom provides if (covered) coverBottom else 0f, LocalTourRing provides ringed) {
        // Keys never move under a warning; a tool's page starts below it, so its own buttons
        // (the mic's Unmute in Levels) aren't hidden
        val below = if (covered && toolOver && (!showSounds || sounds.isEmpty())) with(androidx.compose.ui.platform.LocalDensity.current) { coverHigh.toDp() } else 0.dp
        Column(Modifier.fillMaxSize().padding(top = below)) {
        if (focusHere) {
            FocusPage(
                focus, clock, focusAsk, onFocus, onFocusBreak,
                { onFocusStop(); if (showFocus) open(null) },
                Modifier.weight(1f).padding(vertical = Space.x2), signFollows, onSignFollows,
            )
        } else if (showStats) {
            StatsPage(numbers, Modifier.weight(1f).padding(vertical = Space.x2))
        } else if (showLevels) {
            LevelsPage(state, dialStep, { dialStep = it }, Modifier.weight(1f).padding(vertical = Space.x2), onVolume, onMute, onTick, onStep)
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
        } else if (chatShown) {
            ChatPage(
                chat, mentionNames(deck.twitch, deck.youtube, deck.kick), chatPinned, chatHidden,
                onChatPin, onChatHide, onChatUndoHide, Modifier.weight(1f).padding(vertical = Space.x2).then(swipe), onChatMark,
                giveaway, onGiveawayDraw,
            )
        } else androidx.compose.foundation.layout.BoxWithConstraints(
            Modifier.weight(1f).padding(vertical = Space.x2).then(swipe),
        ) {
        // Square keys sized from the screen (owner, 10 December 2026): upright, three across
        // (four at Small); on its side, six across (owner, 11 Dec), the rest a scroll away
        val inner = maxWidth.value.toInt()
        val list = keySize == KeySize.List
        val sideAcross = sideColumns(inner, keySize)
        val sideSize = if (side && !list) sideKey(inner, sideAcross) else null
        val fixed = if (side) null else tabletColumns(wide, keySize) ?: phoneColumns(wide, keySize)
        val across = fixed ?: columnsFor(inner, keySize)
        val keyHeight = when {
            list -> keySize.height
            sideSize != null -> sideSize
            else -> (inner - Midnight.keyGap * (across - 1)) / across
        }
        val tile: @Composable (Key, Int) -> Unit = { key, height ->
            if (!key.showsOn(screen)) {
                // Kept off this screen on the PC: its place stays, empty, so the keys
                // after it don't move from where they are on the other screens
                Spacer(Modifier.height(height.dp).testTag("kept-off"))
            } else if (shiftOn && key.shift != null) {
                KeyTile(shifted(key), null, { shiftOn = false; onSlot(key, SHIFT) }, height, null, keyWords[key.id], list = list)
            } else {
                KeyTile(key, state, { shiftOn = false; press(it) }, height, numbers, keyWords[key.id], { k, slot -> shiftOn = false; onSlot(k, slot) }, list)
            }
        }
        // Tall bar keys (Edit deck's Keys tall): placed by hand, a tall key taking the
        // places under it; list view keeps its rows
        val pageKeys = keysFor(page?.keys.orEmpty(), screen, deck.tabletOrder)
        if (!showSounds && !list && hasTallBars(pageKeys)) TallKeyGrid(
            pageKeys,
            across = if (sideSize != null) sideAcross else across,
            width = inner,
            keyHeight = keyHeight,
            gap = Midnight.keyGap,
            tile = tile,
        ) else
        LazyVerticalGrid(
            columns = when {
                sideSize != null -> GridCells.Fixed(sideAcross)
                fixed != null -> GridCells.Fixed(fixed)
                else -> GridCells.Adaptive(minSize = keySize.columnWidth.dp)
            },
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(Midnight.keyGap.dp),
            verticalArrangement = Arrangement.spacedBy(Midnight.keyGap.dp),
        ) {
            if (showSounds) {
                // None yet: said where the sounds would be, not under the page's dots
                if (sounds.isEmpty()) item(span = { GridItemSpan(maxLineSpan) }) {
                    BasicText(t("No sounds yet. Add them on your PC: Sounds, Add a sound."), modifier = Modifier.padding(vertical = Space.x2), style = TextRole.mutedL)
                }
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
                // A new PC still in its setup: no page has a key, so say where they come from
                if (noKeysYet(deck)) item(span = { GridItemSpan(maxLineSpan) }) {
                    BasicText(t(NO_KEYS_YET), modifier = Modifier.padding(vertical = Space.x2), style = TextRole.mutedL)
                } else if (pageKeys.isEmpty()) item(span = { GridItemSpan(maxLineSpan) }) {
                    BasicText(t(PAGE_EMPTY), modifier = Modifier.padding(vertical = Space.x2), style = TextRole.mutedL)
                }
                items(pageKeys, key = { it.id }) { key -> tile(key, keyHeight) }
            }
        }
        // Locked (plan 5.18): a cover over the keys takes every tap; holding it unlocks
        if (locked) LockedCover { locked = false }
        }
        }
        }
        TopNotes(state, options, onOptions, effects, onEffects, Modifier.align(Alignment.TopCenter), touring = tourStep != null) // mode, Saver, What's new
        // Over the keys: what it covers takes no tap, TalkBack skips the keys under it, and
        // they stay where they are
        if (covered) Column(
            Modifier.fillMaxWidth().align(Alignment.TopCenter).testTag("deck-cover")
                .onGloballyPositioned { coverBottom = it.boundsInRoot().bottom; coverHigh = it.size.height }
                // TalkBack reads the warning before the keys left in sight
                .semantics { isTraversalGroup = true; traversalIndex = -1f }
                .pointerInput(Unit) { detectTapGestures { } },
        ) {
            if (panicHidden.isNotEmpty()) StillHiddenStrip(panicHidden, onPanicHidden)
            for ((kind, words) in healthShown) HealthBanner(words) { hiddenHealth = hiddenHealth + kind }
            for ((kind, words) in guardShown) {
                AlertBanner(
                    words,
                    onMeantIt = if (kind == "mic_guard") onMeantIt else null,
                    onUnmute = if (kind == "mic_guard") onGuardUnmute else null,
                    onPause = onGuardPause,
                    onMicSettings = if (kind == "silent_mic") onMicSettings else null,
                    meter = options.liveLevels,
                )
            }
        }
        }
        if (showSounds) SoundsFooter(state, sounds, playing, onSoundTest, onStopSound, onVolume)
        if (battery != null) {
            BasicText(t(battery), modifier = Modifier.padding(bottom = Space.x1), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.warnText, fontSize = Type.body))
        }
        // The tour starts with a key to try, so it waits for the first one
        if (tourStep != null && !noKeysYet(deck)) TourCard(tourStep, onTourNext, onTourSkip)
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
        if (!side) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, onSlot = onSlot, rail = false, panicLeft = panicLeft, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, face = options.barFace, panicFace = options.panicFace)
    }
    if (side && !panicLeft) BottomBar(deck, state, canUndo, press, onMic, onUndo, onPanic, onSlot = onSlot, rail = true, pins = barKeys(deck, pageLayout, barPage), tools = dockTools, face = options.barFace, panicFace = options.panicFace)
    if (beside) Column(Modifier.width(SIDE_PANEL_WIDTH.dp).fillMaxHeight().background(Midnight.surface1, Shapes.l).padding(Space.x3)) {
        Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            if (livePanel) Chip("Live", panel == SidePanel.Live) { panel = SidePanel.Live }
            if (hasChat) Chip("Chat", panel == SidePanel.Chat) { panel = SidePanel.Chat }
            Chip("Work", panel == SidePanel.Work) { panel = SidePanel.Work }
        }
        if (panel == SidePanel.Live && livePanel) {
            LivePanel(state, numbers, alerts)
        } else if (panel == SidePanel.Chat) {
            ChatPage(
                chat, mentionNames(deck.twitch, deck.youtube, deck.kick), chatPinned, chatHidden,
                onChatPin, onChatHide, onChatUndoHide, Modifier.weight(1f).padding(top = Space.x2), onChatMark,
                giveaway, onGiveawayDraw,
            )
        } else {
            WorkPanel(deck, state, focus, clock, focusAsk, onFocus, onFocusBreak, onFocusStop, signFollows, onSignFollows, onPutUpSign, press)
        }
    }
    }
    }
    sliderKey?.let { key ->
        BottomSheet(key.label, onClose = { sliderKey = null }) {
            val level = sliderLevel(key, state)
            if (level == null) {
                BasicText(t(sliderWaiting(key)), modifier = Modifier.padding(vertical = Space.x4), style = TextRole.label)
            } else {
                LevelRow(level, onVolume, onMute, dialStep.step, onTick, onStep)
            }
        }
    }
    if (showFind) FindKeySheet(deck.pages, onClose = { showFind = false }, onPick = { found ->
        showFind = false
        open(null)
        when {
            found.key.kind == "group" -> place.enter(found.key)
            else -> {
                place.folder = found.folder
                findPage = found.page.id
                if (runsFromFind(found.key)) press(found.key)
            }
        }
    })
    if (showLook) BottomSheet(
        t("Settings"),
        onClose = { showLook = false },
        // One tab at a time (plan 5.13), not one long scroll
        header = {
            SheetTabs(SETTINGS_TABS, settingsTab) { settingsTab = it }
        },
    ) {
        SettingsBody(
            settingsTab, deck, options, onOptions, keySize, onKeySize, textSize, onTextSize, language, onLanguage,
            panicLeft, onPanicLeft, pageLayout, onPageLayout, effects, onEffects, tallyScene, onTallyScene, onDeskSign,
            phoneName, onRename, onUnpair,
        )
    }
    }
    }
}
