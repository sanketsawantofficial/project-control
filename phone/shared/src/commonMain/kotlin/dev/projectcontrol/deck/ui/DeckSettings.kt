// Levels and the Settings sheet: sliders, tabs, chips and this phone's own choices.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInParent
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

/** One of OBS's two sounds the phone can set: the mic and desktop audio. */
/** The slider key's kind: its sound's volume on the key, a slider when tapped (plan 6.50). */
const val SLIDER_KIND = "volume.slider"

/** Light bar keys (final design, "What a bar key can control"): a lamp's level and warmth. */
val LIGHT_KINDS = setOf("elgato.level", "elgato.warmth", "hue.level", "hue.warmth")

/** Warmth bars show the light's own colour, warm to cool, because there the colour is the value. */
fun isWarmth(kind: String): Boolean = kind.endsWith(".warmth") && kind in LIGHT_KINDS

/** The transition bar (final design): how long OBS's scene transition lasts. */
const val TRANSITION_KIND = "transition.slider"

/** The up and down bar (final design): no level to read, a dash, and − and + press its shortcuts. */
const val STEPS_KIND = "keys.steps"

/** Every slider key: OBS's sound, Windows' own volume and one program's (plan 9.13), lights, the transition and steps. */
val SLIDER_KINDS = setOf(SLIDER_KIND, "pc.volume.slider", "app.volume.slider", TRANSITION_KIND, STEPS_KIND) + LIGHT_KINDS

/** What a slider key's sheet says while the PC hasn't given its volume. */
fun sliderWaiting(key: Key): String = when {
    key.kind == SLIDER_KIND || key.kind == TRANSITION_KIND -> "OBS is closed"
    key.kind in LIGHT_KINDS -> "No answer"
    else -> "Not playing"
}

/**
 * A slider key's sound as the PC says (its keyWords), or null while OBS hasn't said.
 * Its "which" names the key, so the PC sets only that key's own sound.
 */
fun sliderLevel(key: Key, state: JsonObject?): LevelView? {
    val said = (state?.get("keyWords") as? JsonObject)?.get(key.id) as? JsonObject ?: return null
    val volume = (said["level"] as? JsonPrimitive)?.intOrNull ?: return null
    val muted = (said["muted"] as? JsonPrimitive)?.booleanOrNull == true
    val text = (said["text"] as? JsonPrimitive)?.contentOrNull
    return when (key.kind) {
        in LIGHT_KINDS -> LevelView("key:${key.id}", key.label, muted, volume, text, LevelSwitch.Light)
        TRANSITION_KIND -> LevelView("key:${key.id}", key.label, false, volume, text, LevelSwitch.None)
        STEPS_KIND -> LevelView("key:${key.id}", key.label, false, volume, text, LevelSwitch.Steps)
        else -> LevelView("key:${key.id}", key.source ?: key.label, muted, volume)
    }
}

/**
 * What a level's button below the dial does: mute a sound, turn a light on or off, or
 * nothing; Volume is a level with no mute (the sound board's); Steps is an up and down bar, whose − and + each press its shortcut once.
 */
enum class LevelSwitch { Mute, Light, None, Steps, Volume }

/**
 * One level the phone can set. [said] is what the PC says the key reads, like "Warm" or
 * "300 ms", shown in place of a percentage when the level isn't a sound's.
 */
data class LevelView(
    val which: String,
    val name: String,
    val muted: Boolean,
    val volume: Int,
    val said: String? = null,
    val switch: LevelSwitch = LevelSwitch.Mute,
)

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

/** The sound board's own level (final design, Sounds sideways), from the PC's state; null from an older PC. */
fun soundsLevel(state: JsonObject?): LevelView? {
    val level = (state?.get("soundsLevel") as? JsonPrimitive)?.intOrNull ?: return null
    return LevelView("sounds", "All sounds", false, level, switch = LevelSwitch.Volume)
}

/** Settings' tabs on the phone (plan 5.13), the common ones first. */
internal val SETTINGS_TABS = listOf("Look", "While live", "Dock", "Screen", "This phone")


/**
 * Folder tabs (owner, 12 Dec, with a picture): the open tab is a raised card in the
 * sheet's own colour, joined to the page under it, with a bar under its name; the others
 * sit on a darker strip behind it. Pills stay for real choices (tally light, desk sign).
 */
@Composable
internal fun SheetTabs(options: List<String>, chosen: String, onPick: (String) -> Unit) {
    val corner = 16.dp
    // The open tab is whole in sight: a cut "Th" said nothing (hand test, 23 Dec)
    val scroll = rememberScrollState()
    val spots = remember { androidx.compose.runtime.mutableStateMapOf<String, Pair<Float, Float>>() }
    var view by remember { mutableStateOf(0f) }
    val spot = spots[chosen]
    LaunchedEffect(chosen, spot, view) {
        val (x, width) = spot ?: return@LaunchedEffect
        if (view > 0f) scroll.animateScrollTo((scroll.value + intoView(x - scroll.value, width, view, 0f)).toInt())
    }
    Row(
        Modifier
            .padding(bottom = Space.x3)
            .fillMaxWidth()
            .background(Midnight.surface1, RoundedCornerShape(topStart = corner, topEnd = corner))
            .onSizeChanged { view = it.width.toFloat() }
            .horizontalScroll(scroll),
    ) {
        options.forEach { option ->
            val on = option == chosen
            Column(
                Modifier
                    .onPlaced { spots[option] = it.positionInParent().x to it.size.width.toFloat() }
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
internal fun LookSection(words: String, first: Boolean = false) {
    if (!first) Box(Modifier.padding(top = Space.x7).fillMaxWidth().height(1.dp).background(Midnight.line2))
    BasicText(
        t(words),
        modifier = Modifier.padding(top = if (first) Space.x2 else Space.x5).semantics { heading() },
        style = TextRole.heading,
    )
}

/** Look's last part: this phone's name on the PC, and unpairing (module 55). */
@Composable
internal fun ThisPhone(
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
            Chip("Unpair this phone", false, removes = true) { asking = true }
        } else {
            BasicText(t("Unpair? You'll scan the QR code again to use it."), modifier = Modifier.weight(1f), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.label))
            Chip("Cancel", false) { asking = false }
            Chip("Unpair", true, removes = true) { asking = false; onUnpair() }
        }
    }
}

/**
 * Choices in one dark pill track (owner's tab samples, 11 Dec): the chosen one filled
 * white and ticked (plan 5.21: a fill that reads 3 to 1 on the track, and a tick, so
 * never colour alone), the rest dim words with no box of their own. Each is a 44 dp
 * target; the track scrolls.
 */
@Composable
internal fun PillTabs(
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

/**
 * A button chip; `ticked` makes it one of a set to pick from, the chosen one filled and ticked (plan 5.21).
 * `several`: more than one of them can be on.
 * `removes` is for taking something away: a red outline, and solid red only in the question
 * that follows (`chosen`), as on the PC.
 */
@Composable
internal fun Chip(words: String, chosen: Boolean, own: Boolean = false, ticked: Boolean = false, removes: Boolean = false, several: Boolean = false, onClick: () -> Unit) {
    val picked = ticked && chosen
    val fill = when {
        removes && chosen -> Midnight.panic
        picked -> Midnight.chosenFill
        chosen -> Midnight.surface3
        else -> Midnight.surface1
    }
    val ink = when {
        removes && chosen -> Color.White
        removes -> Midnight.liveText
        picked -> Midnight.onChosen
        chosen -> Midnight.text
        else -> Midnight.text2
    }
    Row(
        Modifier
            .heightIn(min = 44.dp)
            .background(fill, Shapes.s)
            .then(
                if (removes && !chosen) Modifier.border(1.dp, Midnight.liveLine, Shapes.s)
                // Daylight: white on white, so a line says it's a choice (hand test, 23 Dec)
                else if (Midnight.day && !chosen) Modifier.border(1.dp, Midnight.choiceEdge, Shapes.s)
                else Modifier,
            )
            .clickable(role = if (several) Role.Checkbox else if (ticked) Role.RadioButton else Role.Button, onClick = onClick)
            .then(if (ticked) Modifier.semantics { selected = chosen } else Modifier)
            .padding(horizontal = Space.x4, vertical = Space.x3),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x1),
    ) {
        if (picked) Icon("check", Midnight.onChosen, 16.dp)
        BasicText(
            if (own) words else t(words),
            style = TextStyle(fontFamily = AppFonts.sans, color = ink, fontSize = Type.body, fontWeight = if (picked || removes) FontWeight.SemiBold else FontWeight.Normal),
        )
    }
}

/** A sound's volume in steps of 10, and its mute, in words: OBS's confirmed values only. */
@Composable
internal fun LevelRow(
    level: LevelView,
    onVolume: (String, Int) -> Unit,
    onMute: (String, Boolean) -> Unit,
    step: Int = 10,
    onTick: () -> Unit = {},
    onStep: (String, Int) -> Unit = { _, _ -> },
) {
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
                when {
                    level.said != null -> t(level.said)
                    level.muted -> t("Muted")
                    else -> "${level.volume}%"
                },
                style = TextStyle(fontFamily = AppFonts.sans, color = if (level.muted) Midnight.liveText else Midnight.text2, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold),
            )
        }
        Row(Modifier.padding(top = Space.x3), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            val (less, more) = when (level.switch) {
                LevelSwitch.Mute -> "Quieter" to "Louder"
                LevelSwitch.Light -> "Dimmer" to "Brighter"
                LevelSwitch.None -> "Shorter" to "Longer"
                LevelSwitch.Steps -> "Down" to "Up"
                LevelSwitch.Volume -> "Quieter" to "Louder"
            }
            val steps = level.switch == LevelSwitch.Steps
            SquareButton("−", less, { if (steps) onStep(level.which, -1) else onVolume(level.which, (level.volume - step).coerceAtLeast(0)) })
            Dial(level.volume, step, level.name, onTick, { onVolume(level.which, it) }, Modifier.weight(1f))
            SquareButton("+", more, { if (steps) onStep(level.which, 1) else onVolume(level.which, (level.volume + step).coerceAtMost(100)) })
        }
        if (level.switch == LevelSwitch.None || level.switch == LevelSwitch.Steps || level.switch == LevelSwitch.Volume) return@Column
        val switchWords = when (level.switch) {
            LevelSwitch.Light -> if (level.muted) "Turn on" else "Turn off"
            else -> if (level.muted) "Unmute" else "Mute"
        }
        BasicText(
            t(switchWords),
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

/**
 * Levels, in the page's place like the other tools (hand test, 23 Dec: laid over the keys it
 * hid the scenes, and stayed there after a tap on Scenes).
 */
@Composable
internal fun LevelsPage(
    state: JsonObject?,
    dialStep: DialStep,
    onDialStep: (DialStep) -> Unit,
    modifier: Modifier,
    onVolume: (String, Int) -> Unit,
    onMute: (String, Boolean) -> Unit,
    onTick: () -> Unit,
    onStep: (String, Int) -> Unit,
) {
    val levels = levelsOf(state)
    Column(modifier.fillMaxWidth().verticalScroll(rememberScrollState())) {
        if (levels.isEmpty()) {
            val closed = (state?.get("obs") as? JsonPrimitive)?.contentOrNull != "connected"
            BasicText(t(if (closed) "OBS is closed" else "No sound found in OBS"), style = TextRole.heading)
            if (closed) BasicText(t(obsClosedHelp), modifier = Modifier.padding(top = Space.x2), style = TextRole.muted)
            return@Column
        }
        BasicText(t("Each step of the dial"), modifier = Modifier.padding(bottom = Space.x1), style = TextRole.label)
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            DialStep.entries.forEach { each -> Chip(each.words, each == dialStep, ticked = true) { onDialStep(each) } }
        }
        for (level in levels) LevelRow(level, onVolume, onMute, dialStep.step, onTick, onStep)
    }
}

/** The Settings sheet's open tab (plan 5.9 and 5.13): one tab at a time, the common choices first. */
@Composable
internal fun SettingsBody(
    settingsTab: String,
    deck: Deck,
    options: PhoneOptions,
    onOptions: (PhoneOptions) -> Unit,
    keySize: KeySize,
    onKeySize: (KeySize) -> Unit,
    textSize: Int,
    onTextSize: (Int) -> Unit,
    language: Language,
    onLanguage: (Language) -> Unit,
    panicLeft: Boolean,
    onPanicLeft: (Boolean) -> Unit,
    pageLayout: PageLayout,
    onPageLayout: (PageLayout) -> Unit,
    effects: Effects,
    onEffects: (Effects) -> Unit,
    tallyScene: String?,
    onTallyScene: (String?) -> Unit,
    onDeskSign: (String?) -> Unit,
    phoneName: String,
    onRename: (String) -> Unit,
    onUnpair: () -> Unit,
) {
    // In sections (plan 5.9): Material 3's sheet with section headers, the common ones first
    @Composable
    fun Label(words: String) = BasicText(t(words), modifier = Modifier.padding(top = Space.x5, bottom = Space.x1), style = TextRole.label)
    @Composable
    fun Switch(words: String, on: Boolean, change: (Boolean) -> Unit) = SwitchRow(words, on, onChange = change)
    @Composable
    fun Chips(content: @Composable () -> Unit) =
        Row(Modifier.padding(top = Space.x1, bottom = Space.x3).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(Space.x2)) { content() }

    if (settingsTab == "Look") {
    LookSection("Colours", first = true)
    // The four looks (final design): the PC's, or one of this phone's own
    Label("Look")
    // The looks keep their names in every language, as on the PC
    Chips { LOOK_WORDS.forEach { (id, words) -> Chip(words, id == options.look, own = id != FOLLOW_PC, ticked = true) { onOptions(options.copy(look = id)) } } }
    if (options.look == FOLLOW_PC) {
        Label("Light or dark: System follows the phone")
        Chips { Theme.entries.forEach { each -> Chip(each.words, each == options.theme, ticked = true) { onOptions(options.copy(theme = each)) } } }
        // At sunset (final design): Android's own dark theme can follow the sun, and System follows it
        if (options.theme == Theme.System) BasicText(t("To change at sunset by itself, set Android's Dark theme to turn on from sunset to sunrise."), style = TextRole.muted)
    }

    LookSection("Keys")
    Label("Key size")
    Chips { KeySize.entries.forEach { size -> Chip(size.words, size == keySize, ticked = true) { onKeySize(size) } } }
    Switch("Show state words on keys", options.keyWords) { onOptions(options.copy(keyWords = it)) }

    // Feel and sound (final design): changes apply at once to the Try me key
    LookSection("Feel and sound")
    TryMeKey()
    Label("Tick when you touch a key")
    Chips { Tick.entries.forEach { each -> Chip(each.words, each == options.tick, ticked = true) { onOptions(options.copy(tick = each)) } } }
    Switch("A second tick when it worked", options.buzz) { onOptions(options.copy(buzz = it)) }
    Switch("Key sounds (never while your mic is on)", options.keySounds) { onOptions(options.copy(keySounds = it)) }
    Switch("Keys move when pressed", options.keysMove) { onOptions(options.copy(keysMove = it)) }
    Label("How long to hold")
    Chips { HoldTime.entries.forEach { each -> Chip(each.words, each == options.hold, ticked = true) { onOptions(options.copy(hold = each)) } } }

    LookSection("Text and language")
    Label("Text size")
    StepSlider(TEXT_SIZES, textSize, "Text size", { size -> textSizeWords(size) }, onTextSize)
    BasicText(textSizeWords(textSize), style = TextRole.caption)
    Label("Language")
    Chips { Language.entries.forEach { each -> Chip(each.words, each == language, own = true, ticked = true) { onLanguage(each) } } }
    }
    if (settingsTab == "Dock") {
    LookSection("Dock", first = true)
    Label("Your hand: Panic and the mic sit where your thumb rests, upright or on its side")
    Chips {
        Chip("Left hand", panicLeft, ticked = true) { onPanicLeft(true) }
        Chip("Right hand", !panicLeft, ticked = true) { onPanicLeft(false) }
    }
    Label("The Panic button shows")
    Chips { Face.entries.forEach { each -> Chip(each.words, each == options.panicFace, ticked = true) { onOptions(options.copy(panicFace = each)) } } }
    Label("The other buttons show")
    Chips { Face.entries.forEach { each -> Chip(each.words, each == options.barFace, ticked = true) { onOptions(options.copy(barFace = each)) } } }
    Label("Bar keys on this phone (up to 2)")
    BarEditor(deck, pageLayout, onPageLayout)
    Label("Tools in the dock (up to 2)")
    Chips {
        DOCK_TOOLS.forEach { tool ->
            Chip(DOCK_TOOL_WORDS.getValue(tool), tool in options.dockTools, ticked = true, several = true) { onOptions(toggleDockTool(options, tool)) }
        }
    }

    }
    if (settingsTab == "Screen") {
    LookSection("Screen", first = true)
    Switch("Full screen (swipe from the edge to see the phone's bars)", options.hideBars) { onOptions(options.copy(hideBars = it)) }
    Switch("Lock to upright", options.upright) { onOptions(options.copy(upright = it)) }
    Label("Keep the screen on")
    Chips { ScreenOn.entries.forEach { each -> Chip(each.words, each == options.screenOn, ticked = true) { onOptions(options.copy(screenOn = each)) } } }
    Switch("Dim after a minute without a tap", options.dim) { onOptions(options.copy(dim = it)) }
    Label("Battery and speed: Balanced saves on a slow phone. Taps, Panic and the mic are never slowed")
    Chips { Effects.entries.forEach { each -> Chip(each.words, each == effects, ticked = true) { onEffects(each) } } }
    if (LocalLowBattery.current) Label("Battery under 20%: Saver is on until you charge")

    }
    if (settingsTab == "While live") {
    LookSection("While live", first = true)
    Switch("Hold pop-ups while live", options.holdPopups) { onOptions(options.copy(holdPopups = it)) }
    Switch("Panic from both volume buttons, pressed together while this app is open", options.volumePanic) { onOptions(options.copy(volumePanic = it)) }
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
        ReportProblem(about.onReport)
    }
    }
}
