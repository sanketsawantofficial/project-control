// The four looks on the phone (final design, "One deck, four looks"): Midnight, Daylight,
// Studio and Mono, the PC's looks.rs values. The phone follows the PC's look unless one is
// picked on the phone (Settings › Look); following, its Light or dark choice still decides
// between a dark look and Daylight, as it always did.
package dev.projectcontrol.deck.ui

import androidx.compose.ui.graphics.Color

/** The looks' ids, in the order Settings › Look shows them. */
val LOOK_IDS = listOf("midnight", "daylight", "studio", "mono")

/** The looks drawn light: dark words, and the light status colours. */
val LIGHT_LOOKS = setOf("daylight", "studio")

/** Settings › Look's choice: "pc" follows the PC, or one of [LOOK_IDS]. */
const val FOLLOW_PC = "pc"

/** Each choice's name in Settings › Look. */
val LOOK_WORDS = mapOf(
    FOLLOW_PC to "Same as the PC",
    "midnight" to "Midnight",
    "daylight" to "Daylight",
    "studio" to "Studio",
    "mono" to "Mono",
)

/**
 * The look the phone shows: the one picked on the phone, or, following the PC, the PC's
 * look (Midnight when it shares none), turned to Daylight when the phone wants light and
 * the look is dark, and to Midnight when it wants dark and the look is light.
 */
fun lookNow(choice: String, pcLook: String?, day: Boolean): String {
    if (choice in LOOK_IDS) return choice
    val pc = pcLook?.takeIf { it in LOOK_IDS } ?: "midnight"
    return when {
        day && pc !in LIGHT_LOOKS -> "daylight"
        !day && pc in LIGHT_LOOKS -> "midnight"
        else -> pc
    }
}

/** Studio: warm grey like studio gear, light keys, a deeper orange (the PC's looks.rs). */
object PhoneStudio {
    /** Surfaces and words, in Midnight.follow()'s order. */
    val all = listOf(
        Color(0xFFBDBCB6), Color(0xFFCFCEC8), Color(0xFFEDECE7), Color(0xFFDEDDD7),
        Color(0xFF9C9B95), Color(0xFF2B2A27), Color(0xFF45443F), Color(0xFF45443F),
    )
    /** Its own orange, Ember, when Studio is picked on the phone. */
    val accent = Color(0xFFE8571E)
    /** Live, on and warning words, darker to read on its grey, and soft lines for them. */
    val liveText = Color(0xFF84181E)
    val liveLine = Color(0xFFE2BDBC)
    val okText = Color(0xFF0F4D2E)
    val okLine = Color(0xFFB7D3C2)
    val warnText = Color(0xFF5E3D00)
    val warnLine = Color(0xFFE0CFA6)
}

/** Mono: black and white only, keys drawn as white outlines, a white accent. */
object PhoneMono {
    val all = listOf(
        Color(0xFF000000), Color(0xFF000000), Color(0xFF000000), Color(0xFF1C1C1C),
        Color(0xFFFFFFFF), Color(0xFFFFFFFF), Color(0xFFE4E4E7), Color(0xFFBDBDC2),
    )
    val accent = Color(0xFFFFFFFF)
}
