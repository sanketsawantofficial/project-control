// The Midnight colours (docs/design/build-guide.md, 3), the same values as
// project_control/ui/phone/design.css. tests/test_new_stack.py checks they agree.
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
    // These five follow the PC's Settings › Look (accent and contrast) when it shares them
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
        when (contrast) {
            "high" -> {
                text = MidnightBase.text
                text2 = lerp(MidnightBase.text2, MidnightBase.text, 0.5f)
                text3 = lerp(MidnightBase.text3, MidnightBase.text, 0.4f)
            }
            "soft" -> {
                text = lerp(MidnightBase.text, MidnightBase.text2, 0.2f)
                text2 = MidnightBase.text2
                text3 = MidnightBase.text3
            }
            else -> {
                text = MidnightBase.text
                text2 = MidnightBase.text2
                text3 = MidnightBase.text3
            }
        }
    }

    /** "#RRGGBB" as a colour; anything else is null. */
    fun colour(value: Any?): Color? {
        val text = (value as? JsonPrimitive)?.contentOrNull ?: return null
        if (!Regex("#[0-9A-Fa-f]{6}").matches(text)) return null
        return Color(0xFF000000 or text.drop(1).toLong(16))
    }
    val bg = Color(0xFF0A0912)
    val surface1 = Color(0xFF15131F)
    val surface2 = Color(0xFF1D1A2A)
    val line2 = Color(0xFF332F45)
    val surface3 = Color(0xFF28243A)
    val live = Color(0xFFE5484D)
    val liveText = Color(0xFFFF9B96)
    val liveLine = Color(0xFF64233A)
    val ok = Color(0xFF33C08A)
    val okText = Color(0xFF74E3B2)
    val okLine = Color(0xFF1D5840)
}

/** Midnight's own values for the colours above that can follow the PC. */
object MidnightBase {
    val text = Color(0xFFF0EEF8)
    val text2 = Color(0xFFACA7C0)
    val text3 = Color(0xFF918BA8)
    val accent = Color(0xFF6B4EF6)
    val link = Color(0xFFB3A4FF)
}
