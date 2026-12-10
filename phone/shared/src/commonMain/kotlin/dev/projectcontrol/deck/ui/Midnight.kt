// The Midnight colours (docs/design/build-guide.md, 3), the same values as
// the PC window. tests/contrast.test.mjs checks they agree and read.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

object Midnight {
    // These follow the PC's Settings › Look when it shares it: the accent and contrast,
    // and a dark look's surfaces (Graphite, Deep sea, Neon Coast)
    var bg by mutableStateOf(MidnightBase.bg)
    var surface1 by mutableStateOf(MidnightBase.surface1)
    var surface2 by mutableStateOf(MidnightBase.surface2)
    var surface3 by mutableStateOf(MidnightBase.surface3)
    var line2 by mutableStateOf(MidnightBase.line2)
    var text by mutableStateOf(MidnightBase.text)
    var text2 by mutableStateOf(MidnightBase.text2)
    var text3 by mutableStateOf(MidnightBase.text3)
    var accent by mutableStateOf(MidnightBase.accent)
    var link by mutableStateOf(MidnightBase.link)

    /**
     * The PC's look (the deck message's `look`): its accent and link, already through the
     * PC's contrast guard, and its contrast. Null puts Midnight's own colours back.
     */
    fun follow(look: JsonObject?) {
        val accentSent = look?.let { colour(it["accent"]) }
        val linkSent = look?.let { colour(it["link"]) }
        val contrast = (look?.get("contrast") as? JsonPrimitive)?.contentOrNull ?: "normal"
        accent = accentSent ?: MidnightBase.accent
        link = linkSent ?: MidnightBase.link
        // A dark look's surfaces, all or none: a half-sent set falls back to Midnight
        val sent = look?.get("surfaces") as? JsonObject
        val names = listOf("bg", "surface1", "surface2", "surface3", "line2", "text", "text2", "text3")
        val got = names.map { colour(sent?.get(it)) }
        val set = if (got.all { it != null }) got.map { it!! } else null
        bg = set?.get(0) ?: MidnightBase.bg
        surface1 = set?.get(1) ?: MidnightBase.surface1
        surface2 = set?.get(2) ?: MidnightBase.surface2
        surface3 = set?.get(3) ?: MidnightBase.surface3
        line2 = set?.get(4) ?: MidnightBase.line2
        val baseText = set?.get(5) ?: MidnightBase.text
        val baseText2 = set?.get(6) ?: MidnightBase.text2
        val baseText3 = set?.get(7) ?: MidnightBase.text3
        when (contrast) {
            "high" -> {
                text = baseText
                text2 = lerp(baseText2, baseText, 0.5f)
                text3 = lerp(baseText3, baseText, 0.4f)
            }
            "soft" -> {
                text = lerp(baseText, baseText2, 0.2f)
                text2 = baseText2
                text3 = baseText3
            }
            else -> {
                text = baseText
                text2 = baseText2
                text3 = baseText3
            }
        }
    }

    /** "#RRGGBB" as a colour; anything else is null. */
    fun colour(value: Any?): Color? {
        val text = (value as? JsonPrimitive)?.contentOrNull ?: return null
        if (!Regex("#[0-9A-Fa-f]{6}").matches(text)) return null
        return Color(0xFF000000 or text.drop(1).toLong(16))
    }
    /** Dims the screen under a sheet */
    val scrim = Color(0x99000000)
    val live = Color(0xFFE5484D)
    val liveText = Color(0xFFFF9B96)
    val liveLine = Color(0xFF64233A)
    val ok = Color(0xFF33C08A)
    val okText = Color(0xFF74E3B2)
    val okLine = Color(0xFF1D5840)
}

/** Midnight's own values for the colours above that can follow the PC. */
object MidnightBase {
    val bg = Color(0xFF0A0912)
    val surface1 = Color(0xFF15131F)
    val surface2 = Color(0xFF1D1A2A)
    val surface3 = Color(0xFF28243A)
    val line2 = Color(0xFF332F45)
    val text = Color(0xFFF0EEF8)
    val text2 = Color(0xFFACA7C0)
    val text3 = Color(0xFF918BA8)
    val accent = Color(0xFF6B4EF6)
    val link = Color(0xFFB3A4FF)
}
