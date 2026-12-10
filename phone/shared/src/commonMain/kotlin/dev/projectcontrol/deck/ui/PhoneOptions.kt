// This phone's own choices in Look (modules 49 and 55): buzz on a tap, upright only, the
// phone's own bars hidden, when the screen stays on, dim when idle, and the battery
// warning, and the Effects switches: hold pop-ups while live, scene pictures, live levels.
// Kept on the phone; the PC never sees them.
package dev.projectcontrol.deck.ui

/** Keep the screen on: while connected to the PC (the first choice), only while live,
 *  or as the phone's own setting says. */
enum class ScreenOn(val words: String) { Connected("While connected"), Live("While live"), Phone("Phone's setting") }

data class PhoneOptions(
    /** Buzz when I tap: a light tick on every key and bar tap. */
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
    /** Words on the bar: off, the bar shows icons and colours only (the minimal look, owner
     *  10 December 2026); screen readers hear the words either way. */
    val barWords: Boolean = false,
)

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
    if (options.barWords) add("barWords")
    add("screen=${options.screenOn.name}")
}.joinToString(",")

fun decodeOptions(text: String?): PhoneOptions {
    val parts = text.orEmpty().split(',').map { it.trim() }.toSet()
    val screen = parts.firstOrNull { it.startsWith("screen=") }?.removePrefix("screen=")
    return PhoneOptions(
        buzz = "buzz" in parts,
        upright = "upright" in parts,
        hideBars = "showBars" !in parts,
        dim = "dim" in parts,
        holdPopups = "holdPopups" in parts,
        scenePictures = "noPictures" !in parts,
        liveLevels = "noLevels" !in parts,
        barWords = "barWords" in parts,
        screenOn = ScreenOn.entries.firstOrNull { it.name == screen } ?: ScreenOn.Connected,
    )
}

/** A name for this phone as the PC will keep it: trimmed, and never empty. */
fun phoneNameToSend(typed: String): String? = typed.trim().takeIf { it.isNotEmpty() }
