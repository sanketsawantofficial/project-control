package dev.projectcontrol.deck.ui

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight

/**
 * Text roles (plan 2.6, docs/design/tokens.json "text"): the size, weight and colour of
 * each kind of words, defined once. Getters, so a change of look recolours them.
 * Add to one with copy(), e.g. TextRole.mutedL.copy(lineHeight = 24.sp).
 */
object TextRole {
    /** A screen's title */
    val pageTitle get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.titleL, fontWeight = FontWeight.SemiBold)
    /** A sheet's or card's title */
    val headingS get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.titleS, fontWeight = FontWeight.SemiBold)
    /** A row's name */
    val heading get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold)
    /** Main words */
    val bodyL get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL)
    /** Words under a title */
    val mutedL get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.bodyL)
    /** Smaller words under a title */
    val muted get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.body)
    /** Small words beside something */
    val label get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.label)
    /** The smallest words */
    val caption get() = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text3, fontSize = Type.caption)
}
