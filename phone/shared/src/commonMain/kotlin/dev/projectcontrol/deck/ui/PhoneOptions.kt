// This phone's own choices in Look (modules 49 and 55): buzz on a tap, upright only, the
// phone's own bars hidden, when the screen stays on, dim when idle, and the battery
// warning, and the Effects switches: hold pop-ups while live, scene pictures, live levels.
// Kept on the phone; the PC never sees them.
package dev.projectcontrol.deck.ui

/** Keep the screen on: while connected to the PC (the first choice), only while live,
 *  or as the phone's own setting says. */
enum class ScreenOn(val words: String) { Connected("While connected"), Live("While live"), Phone("Phone's setting") }

/** Light or dark (plan 4.20): as the phone's own setting is, or always one. */
enum class Theme(val words: String) { System("System"), Light("Light"), Dark("Dark") }

/** Whether the phone shows Light now. */
fun dayNow(theme: Theme, phoneIsDark: Boolean): Boolean = when (theme) {
    Theme.System -> !phoneIsDark
    Theme.Light -> true
    Theme.Dark -> false
}

/** What a button in the dock shows (owner, 22 December 2026): each person picks, for Panic
 *  and for the rest. Screen readers hear the words with every choice. */
enum class Face(val words: String) { Both("Icon and text"), Words("Text only"), Icon("Icon only") }

data class PhoneOptions(
    /** Buzz when a tap works: a tick when the PC confirms a key, two when it fails (plan 6.86). */
    val buzz: Boolean = false,
    /** Lock to upright: the deck never turns on its side. */
    val upright: Boolean = false,
    /** Full screen (plan 5.4, on from the start): the clock and the back buttons slide away
     *  while the deck is open; a swipe from the edge brings them back for a moment. */
    val hideBars: Boolean = true,
    val screenOn: ScreenOn = ScreenOn.Connected,
    /** Dim when idle: the screen goes dark after a minute without a tap; a tap brings it back. */
    val dim: Boolean = false,
    /** Hold pop-ups while live: the deck's notes wait until the stream ends. Safety
     *  (Mic Guard, Panic) and a key's own state always show. */
    val holdPopups: Boolean = false,
    /** Scene pictures on the Preview page: off, the phone asks the PC for none. */
    val scenePictures: Boolean = true,
    /** Live levels: the moving voice meter in Mic Guard's warning (its words stay). */
    val liveLevels: Boolean = true,
    /** State words on keys ("On air", "Muted"), and the name of a key that shows its icon
     *  alone; off, icons, indicators and colour say it (the minimal look). */
    val keyWords: Boolean = false,
    /** The dock's buttons: icons alone from the start (owner, 10 December 2026). */
    val barFace: Face = Face.Icon,
    /** Panic: its icon and its word from the start, so it's found in a hurry. */
    val panicFace: Face = Face.Both,
    /** Tools in the dock (plan 5.8), from DOCK_TOOLS, at most DOCK_TOOLS_MAX: each opens a
     *  page the phone already has. Never a key that runs a program, shortcut or website. */
    val dockTools: List<String> = emptyList(),
    /** Light, dark or as the phone is (plan 4.20); System from the start, like the PC. */
    val theme: Theme = Theme.System,
    /** The look (final design): [FOLLOW_PC], or Midnight, Daylight, Studio or Mono picked
     *  on this phone. Following the PC, [theme] still picks light or dark. */
    val look: String = FOLLOW_PC,
    /** Panic from both volume buttons pressed together, while the app is open (flow
     *  review item 43). Off from the start, so the buttons do only what they always did. */
    val volumePanic: Boolean = false,
    /** Feel and sound (final design): the tick when a key is touched, key sounds (never
     *  while the mic is on), keys that move when pressed, and how long to hold. */
    val tick: Tick = Tick.Light,
    val keySounds: Boolean = false,
    val keysMove: Boolean = true,
    val hold: HoldTime = HoldTime.Normal,
    /** "Make this phone faster?" was answered (final design): it never asks again. */
    val saverAsked: Boolean = false,
    /** The version What's new was put off for with Later: hidden until the next one. */
    val laterVersion: String = "",
)

/** The tools the dock can hold, in the order it shows them. */
val DOCK_TOOLS = listOf("sounds", "chat", "preview", "plan", "focus", "levels", "stats", "lock")

const val DOCK_TOOLS_MAX = 2

/** A tool on or off in the dock: in DOCK_TOOLS' order, never more than DOCK_TOOLS_MAX. */
fun toggleDockTool(options: PhoneOptions, tool: String): PhoneOptions {
    if (tool !in DOCK_TOOLS) return options
    val now = options.dockTools
    val next = when {
        tool in now -> now - tool
        now.size >= DOCK_TOOLS_MAX -> return options
        else -> now + tool
    }
    return options.copy(dockTools = DOCK_TOOLS.filter { it in next })
}

/** The note to show now. `hold`: the person asked and this note may wait (it worked, and
 *  isn't Panic's or Undo's); then it's held while live. Once the stream ends, the last
 *  one held shows, until a new one comes. */
fun noteToShow(toast: String?, held: String?, live: Boolean, hold: Boolean): String? = when {
    hold && live -> null
    !toast.isNullOrBlank() -> toast
    else -> held?.let { "While live: $it" }
}

/** A minute with no tap, then dim. */
const val DIM_AFTER_MS = 60_000L

/** At or under this, while live and not charging, the phone says to plug it in. */
const val LOW_BATTERY = 20

/** Whether the deck keeps the screen lit now. */
fun keepAwake(choice: ScreenOn, connected: Boolean, live: Boolean): Boolean = when (choice) {
    ScreenOn.Connected -> connected
    ScreenOn.Live -> connected && live
    ScreenOn.Phone -> false
}

/** Whether to dim now: only on the deck, never over a warning, never on a tally light or
 *  desk sign (they are there to be seen), and only after a minute without a tap. */
fun dimNow(on: Boolean, idleMs: Long, onTheDeck: Boolean, warning: Boolean): Boolean =
    on && onTheDeck && !warning && idleMs >= DIM_AFTER_MS

/** "Phone battery 15%: plug it in" while live, low and not charging; otherwise nothing. */
fun batteryWords(percent: Int?, charging: Boolean, live: Boolean): String? =
    if (percent != null && live && !charging && percent <= LOW_BATTERY) "Phone battery $percent%: plug it in" else null

/** Store and read the options as one short line ("buzz,upright,screen=Live"). */
fun encodeOptions(options: PhoneOptions): String = buildList {
    if (options.buzz) add("buzz")
    if (options.upright) add("upright")
    if (!options.hideBars) add("showBars")
    if (options.dim) add("dim")
    if (options.holdPopups) add("holdPopups")
    if (!options.scenePictures) add("noPictures")
    if (!options.liveLevels) add("noLevels")
    if (options.keyWords) add("keyWords")
    if (options.barFace != Face.Icon) add("bar=${options.barFace.name}")
    if (options.panicFace != Face.Both) add("panic=${options.panicFace.name}")
    if (options.volumePanic) add("volumePanic")
    if (options.dockTools.isNotEmpty()) add("dock=" + options.dockTools.joinToString("+"))
    if (options.theme != Theme.System) add("theme=${options.theme.name}")
    if (options.look != FOLLOW_PC) add("look=${options.look}")
    if (options.tick != Tick.Light) add("tick=${options.tick.name}")
    if (options.keySounds) add("keySounds")
    if (!options.keysMove) add("still")
    if (options.hold != HoldTime.Normal) add("hold=${options.hold.name}")
    if (options.saverAsked) add("saverAsked")
    if (options.laterVersion.isNotEmpty()) add("later=${options.laterVersion.filter { it.isLetterOrDigit() || it in ".-" }}")
    add("screen=${options.screenOn.name}")
}.joinToString(",")

fun decodeOptions(text: String?): PhoneOptions {
    val parts = text.orEmpty().split(',').map { it.trim() }.toSet()
    val screen = parts.firstOrNull { it.startsWith("screen=") }?.removePrefix("screen=")
    val theme = parts.firstOrNull { it.startsWith("theme=") }?.removePrefix("theme=")
    val look = parts.firstOrNull { it.startsWith("look=") }?.removePrefix("look=")
    val dock = parts.firstOrNull { it.startsWith("dock=") }?.removePrefix("dock=").orEmpty().split('+')
    val tick = parts.firstOrNull { it.startsWith("tick=") }?.removePrefix("tick=")
    val hold = parts.firstOrNull { it.startsWith("hold=") }?.removePrefix("hold=")
    val later = parts.firstOrNull { it.startsWith("later=") }?.removePrefix("later=")
    val bar = parts.firstOrNull { it.startsWith("bar=") }?.removePrefix("bar=")
    val panic = parts.firstOrNull { it.startsWith("panic=") }?.removePrefix("panic=")
    // Phones up to 0.91 had one switch for the words on keys and on the bar
    val oldWords = "barWords" in parts
    return PhoneOptions(
        buzz = "buzz" in parts,
        upright = "upright" in parts,
        hideBars = "showBars" !in parts,
        dim = "dim" in parts,
        holdPopups = "holdPopups" in parts,
        scenePictures = "noPictures" !in parts,
        liveLevels = "noLevels" !in parts,
        keyWords = oldWords || "keyWords" in parts,
        barFace = Face.entries.firstOrNull { it.name == bar } ?: if (oldWords) Face.Both else Face.Icon,
        panicFace = Face.entries.firstOrNull { it.name == panic } ?: Face.Both,
        volumePanic = "volumePanic" in parts,
        dockTools = DOCK_TOOLS.filter { it in dock }.take(DOCK_TOOLS_MAX),
        screenOn = ScreenOn.entries.firstOrNull { it.name == screen } ?: ScreenOn.Connected,
        theme = Theme.entries.firstOrNull { it.name == theme } ?: Theme.System,
        look = look?.takeIf { it in LOOK_IDS } ?: FOLLOW_PC,
        tick = Tick.entries.firstOrNull { it.name == tick } ?: Tick.Light,
        keySounds = "keySounds" in parts,
        keysMove = "still" !in parts,
        hold = HoldTime.entries.firstOrNull { it.name == hold } ?: HoldTime.Normal,
        saverAsked = "saverAsked" in parts,
        laterVersion = later.orEmpty(),
    )
}

/** A name for this phone as the PC will keep it: trimmed, and never empty. */
fun phoneNameToSend(typed: String): String? = typed.trim().takeIf { it.isNotEmpty() }

/** Whether the phone's own setting is dark now, for Theme.System. */
@androidx.compose.runtime.Composable
fun phoneIsDark(): Boolean = androidx.compose.foundation.isSystemInDarkTheme()
