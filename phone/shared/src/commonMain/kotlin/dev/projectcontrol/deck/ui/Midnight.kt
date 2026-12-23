// The Midnight colours (docs/design/build-guide.md, 3), the same values as
// the PC window. tests/contrast.test.mjs checks they agree and read.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

object Midnight {
    // These follow the PC's Settings › Look when it shares it: the accent and contrast,
    // and a dark look's surfaces. Without them, the phone's own: AMOLED Black (PhoneLook)
    var bg by mutableStateOf(PhoneLook.bg)
    var surface1 by mutableStateOf(PhoneLook.surface1)
    var surface2 by mutableStateOf(PhoneLook.surface2)
    var surface3 by mutableStateOf(PhoneLook.surface3)
    var line2 by mutableStateOf(PhoneLook.line2)
    var text by mutableStateOf(PhoneLook.text)
    var text2 by mutableStateOf(PhoneLook.text2)
    var text3 by mutableStateOf(PhoneLook.text3)
    var accent by mutableStateOf(MidnightBase.accent)
    var link by mutableStateOf(MidnightBase.link)
    /** Marks and words on a solid accent (plan 6.72): dark on a bright accent like Orange. */
    /** A light's warmth on warmth bars: the colour is the value, the same in every look. */
    val warmLight: Color get() = MidnightBase.warmLight
    val coolLight: Color get() = MidnightBase.coolLight
    val onAccent: Color get() = if (accent.luminance() > 0.18f) Color(0xFF17110A) else Color.White
    /** How keys are drawn (the PC's Settings › Look › Keys): "soft", "solid" or "outline". */
    var keyStyle by mutableStateOf("soft")
    /** The PC's Look and feel (final design): how round the keys' corners are, as a share
     *  of the design's corner, and the gap between keys in dp. */
    var keyRound by mutableStateOf(1f)
    var keyGap by mutableStateOf(KEY_GAP)
    /** The PC's Settings › Look › Background glow: a soft accent light behind the deck. */
    var glow by mutableStateOf(false)
    /** Light (plan 4.20): the phone's System, Light or Dark choice in Settings › Screen.
     *  Light keeps the PC's accent and key style but always uses the Light surfaces. */
    var day by mutableStateOf(false)
        private set
    /** The look shown (final design): "midnight", "daylight", "studio" or "mono". */
    var look by mutableStateOf("midnight")
        private set
    private var lastLook: JsonObject? = null
    /** Settings › Look's choice: [FOLLOW_PC], or a look picked on this phone. */
    private var choice = FOLLOW_PC
    private var wantsDay = false

    /** Light or dark now, following the PC's look as last sent. */
    fun useDay(on: Boolean) = useLook(FOLLOW_PC, on)

    /**
     * The look picked on this phone, or [FOLLOW_PC]; and whether the phone wants light now
     * (Light or dark), which decides only while following the PC.
     */
    fun useLook(chosen: String, light: Boolean) {
        choice = if (chosen in LOOK_IDS) chosen else FOLLOW_PC
        wantsDay = light
        follow(lastLook)
    }

    /**
     * The PC's look (the deck message's `look`): its accent and link, already through the
     * PC's contrast guard, and its contrast. Null puts the phone's own look back.
     */
    fun follow(look: JsonObject?) {
        lastLook = look
        val pcLook = (look?.get("id") as? JsonPrimitive)?.contentOrNull
        val shown = lookNow(choice, pcLook, wantsDay)
        val own = choice != FOLLOW_PC
        this.look = shown
        day = shown in LIGHT_LOOKS
        val accentSent = look?.let { colour(it["accent"]) }
        val linkSent = look?.let { colour(it["link"]) }
        val contrast = (look?.get("contrast") as? JsonPrimitive)?.contentOrNull ?: "normal"
        val styleSent = (look?.get("keyStyle") as? JsonPrimitive)?.contentOrNull
        // Mono draws every key as a white outline, whoever picked it
        keyStyle = if (shown == "mono") "outline" else when (styleSent) {
            "solid" -> "solid"
            "outline" -> "outline"
            else -> "soft"
        }
        glow = (look?.get("glow") as? JsonPrimitive)?.contentOrNull != "false"
        keyRound = keyRoundFor((look?.get("keyShape") as? JsonPrimitive)?.contentOrNull)
        keyGap = keyGapFor((look?.get("spacing") as? JsonPrimitive)?.contentOrNull)
        Season.switchedOn = (look?.get("festive") as? JsonPrimitive)?.contentOrNull != "false"
        // A look picked on the phone brings its own accent: Studio's Ember, Mono's white
        accent = when {
            own && shown == "studio" -> PhoneStudio.accent
            own && shown == "mono" -> PhoneMono.accent
            else -> accentSent ?: MidnightBase.accent
        }
        // A dark look's surfaces from the PC, all or none: a half-sent set falls back to the
        // phone's own. Only while following the PC's own dark look
        val sent = look?.get("surfaces") as? JsonObject
        val names = listOf("bg", "surface1", "surface2", "surface3", "line2", "text", "text2", "text3")
        val got = names.map { colour(sent?.get(it)) }
        val fromPc = if (!own && shown == (pcLook ?: shown) && got.all { it != null }) got.map { it!! } else null
        val set = when (shown) {
            "daylight" -> PhoneDay.all
            "studio" -> PhoneStudio.all
            "mono" -> fromPc ?: PhoneMono.all
            else -> fromPc
        }
        link = when {
            day -> readableOn(accent, set?.get(0) ?: PhoneDay.bg)
            own && shown == "mono" -> PhoneMono.accent
            else -> linkSent ?: MidnightBase.link
        }
        bg = set?.get(0) ?: PhoneLook.bg
        surface1 = set?.get(1) ?: PhoneLook.surface1
        surface2 = set?.get(2) ?: PhoneLook.surface2
        surface3 = set?.get(3) ?: PhoneLook.surface3
        line2 = set?.get(4) ?: PhoneLook.line2
        val baseText = set?.get(5) ?: PhoneLook.text
        val baseText2 = set?.get(6) ?: PhoneLook.text2
        val baseText3 = set?.get(7) ?: PhoneLook.text3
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
    /** Panic's fill (final design): never changes with the look */
    val panic: Color get() = MidnightBase.panic
    val liveText: Color get() = if (look == "studio") PhoneStudio.liveText else if (day) PhoneDay.liveText else MidnightBase.liveText
    val liveLine: Color get() = if (look == "studio") PhoneStudio.liveLine else if (day) PhoneDay.liveLine else MidnightBase.liveLine
    val ok = Color(0xFF33C08A)
    val okText: Color get() = if (look == "studio") PhoneStudio.okText else if (day) PhoneDay.okText else MidnightBase.okText
    val okLine: Color get() = if (look == "studio") PhoneStudio.okLine else if (day) PhoneDay.okLine else MidnightBase.okLine
    /** Amber: a problem to fix or a stream warning. Solid red stays for live, muted and
     *  Panic alone, so a problem never looks like being on air (flow review 33). */
    val warn = Color(0xFFF5B83D)
    val warnText: Color get() = if (look == "studio") PhoneStudio.warnText else if (day) PhoneDay.warnText else MidnightBase.warnText
    val warnLine: Color get() = if (look == "studio") PhoneStudio.warnLine else if (day) PhoneDay.warnLine else MidnightBase.warnLine

    /** The colour darkened until it reads 7 to 1 on this background, as the PC does for
     *  links on its Light look (looks.rs, link_for). */
    fun readableOn(colour: Color, background: Color): Color {
        var t = 0f
        var out = colour
        while (contrast(out, background) < 7f && t < 1f) {
            t += 0.05f
            out = lerp(colour, Color.Black, t)
        }
        return out
    }

    /** A key's edge on the Light look (plan 5.21): the line colour, darkened until it
     *  reads 3 to 1 on the page, as WCAG 1.4.11 asks of a control's edge. */
    /** The line round a choice you can pick on Daylight, where its fill is the page's own white. */
    val choiceEdge: Color get() = reaching(line2, surface1, 3f)
    val keyEdge: Color get() = reaching(line2, bg, 3f)

    /** The chosen option's fill, the same on every screen and on the PC: white (near black
     *  on a light look), so the accent stays for the one main action on a screen. */
    val chosenFill: Color get() = text

    /** The tick and words on [chosenFill]. */
    val onChosen: Color get() = bg

    /** The colour moved towards black or white, whichever gets there first, until it reads
     *  [ratio] to 1 on [background]; as it is if it already does. */
    fun reaching(colour: Color, background: Color, ratio: Float): Color {
        if (contrast(colour, background) >= ratio) return colour
        val towards = if (background.luminance() > 0.4f) Color.Black else Color.White
        var t = 0f
        var out = colour
        while (contrast(out, background) < ratio && t < 1f) {
            t += 0.05f
            out = lerp(colour, towards, t)
        }
        return out
    }

    fun contrast(a: Color, b: Color): Float {
        val (hi, lo) = listOf(a.luminance(), b.luminance()).sortedDescending()
        return (hi + 0.05f) / (lo + 0.05f)
    }
}

/** Midnight's values (docs/design/tokens.json, written by scripts/tokens.mjs). */
object MidnightBase {
    val bg = Color(0xFF000000)
    val surface1 = Color(0xFF0F0F11)
    val surface2 = Color(0xFF17171A)
    val surface3 = Color(0xFF1D1D21)
    val line2 = Color(0xFF222226)
    val text = Color(0xFFF4F4F5)
    val text2 = Color(0xFFA9A9B1)
    val text3 = Color(0xFF8A8A92)
    val accent = Color(0xFFF7931E)
    val link = Color(0xFFFFB870)
    /** Panic and destructive buttons: white words read 5.3 to 1. Live red is for dots only. */
    val panic = Color(0xFFC8333A)
    // A light's warmth on warmth bars: the colour is the value, the same in every look
    val warmLight = Color(0xFFFFB15C)
    val coolLight = Color(0xFFCFE3FF)
    val liveText = Color(0xFFFF9B96)
    val liveLine = Color(0xFF64233A)
    val okText = Color(0xFF74E3B2)
    val okLine = Color(0xFF1D5840)
    val warnText = Color(0xFFFFD27A)
    val warnLine = Color(0xFF6B521C)
}

/** The keys' corners the PC sends: Square, Rounded (the design's) or Round. */
fun keyRoundFor(shape: String?): Float = when (shape) {
    "square" -> 0.35f
    "round" -> 1.8f
    else -> 1f
}

/** The gap between keys the PC sends, in dp: Compact, Normal (the design's) or Roomy. */
fun keyGapFor(spacing: String?): Int = when (spacing) {
    "compact" -> 6
    "roomy" -> 14
    else -> KEY_GAP
}
