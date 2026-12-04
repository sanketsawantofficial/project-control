// The phone app in other languages (Look › Language). The app's words are written in
// English; here are the same words in Hindi. Key names, scene names, deck names and chat
// are the person's own words and are never changed.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf

/** A language, named in itself so anyone can find their own. */
enum class Language(val words: String) {
    English("English"),
    Hindi("हिन्दी"),
}

val LocalLanguage = staticCompositionLocalOf { Language.English }

/** The app's English words in [language]; words it doesn't know stay as they are. */
fun translate(english: String, language: Language): String {
    if (language == Language.English) return english
    HINDI[english]?.let { return it }
    if (english.endsWith(" Hold to use")) {
        return "${translate(english.removeSuffix(" Hold to use"), language)} ${HINDI.getValue("Hold to use")}".trim()
    }
    STEPS.matchEntire(english)?.let { return "${it.groupValues[1]} चरण" }
    SILENT.matchEntire(english)?.let {
        val unit = if (it.groupValues[2].startsWith("minute")) "मिनट" else "सेकंड"
        return "आपका माइक ${it.groupValues[1]} $unit से शांत है। क्या वह लगा और चालू है?"
    }
    // "On air: Scene": the app's words before the colon, the person's own after it
    val colon = english.indexOf(": ")
    if (colon > 0) HINDI[english.substring(0, colon)]?.let { return it + english.substring(colon) }
    return english
}

/** [translate] into the language this phone shows. */
@Composable
fun t(english: String): String = translate(english, LocalLanguage.current)

private val STEPS = Regex("(\\d+) steps")
private val SILENT = Regex("Your mic has been silent for (\\d+) (minutes?|seconds?)\\. Is it plugged in and on\\?")

private val HINDI = mapOf(
    // The deck
    "On air" to "ऑन एयर",
    "Off air" to "ऑफ़ एयर",
    "On" to "चालू",
    "Off" to "बंद",
    "Live" to "लाइव",
    "Muted" to "म्यूट",
    "Showing" to "दिख रहा है",
    "Recording" to "रिकॉर्डिंग",
    "Folder" to "फ़ोल्डर",
    "Hold to use" to "दबाए रखें",
    "OBS is closed" to "OBS बंद है",
    "Waiting for PC" to "PC का इंतज़ार",
    "Back" to "वापस",
    "Undo" to "वापस",
    "Panic" to "पैनिक",
    "Mic on" to "माइक चालू",
    "Mic muted" to "माइक बंद",
    "Undo Panic" to "पैनिक वापस लें",
    "Panic: hide the stream" to "पैनिक: स्ट्रीम छिपाएं",
    "Hidden. Tap Undo to bring it back." to "छिप गया। वापस लाने के लिए वापस दबाएं।",
    "Nothing to undo" to "वापस लेने को कुछ नहीं",
    "Chat" to "चैट",
    "Sounds" to "आवाज़ें",
    "Look" to "रूप",
    "Levels" to "आवाज़ के स्तर",
    "Hide levels" to "स्तर छिपाएं",
    "Mute" to "म्यूट करें",
    "Unmute" to "अनम्यूट करें",
    "Stop the sound" to "आवाज़ रोकें",
    "Waiting for chat…" to "चैट का इंतज़ार…",
    "Language" to "भाषा",
    "Key size" to "बटन का आकार",
    "Large" to "बड़ा",
    "Medium" to "मध्यम",
    "Small" to "छोटा",
    "List" to "सूची",
    "Tally light: this phone turns red while this scene is on air" to "टैली लाइट: यह सीन ऑन एयर होने पर यह फ़ोन लाल हो जाता है",
    "Tally off" to "टैली बंद",
    // Mic Guard and the check
    "You're talking, but your mic is muted" to "आप बोल रहे हैं, पर आपका माइक म्यूट है",
    "I meant it" to "जानबूझकर किया",
    "Unmute" to "माइक चालू करें",
    "Unmuting…" to "चालू हो रहा है…",
    "Pause 10 min" to "10 मिनट रोकें",
    "Mic Guard paused until" to "माइक गार्ड रुका है, तक",
    "Turn on now" to "अभी चालू करें",
    "Mic Guard is on" to "माइक गार्ड चालू है",
    "Mic Guard is on." to "माइक गार्ड चालू है।",
    "Mic Guard is off." to "माइक गार्ड बंद है।",
    "Before you go live" to "लाइव जाने से पहले",
    "Go live anyway" to "फिर भी लाइव जाएं",
    "Not now" to "अभी नहीं",
    "Fix" to "ठीक करें",
    // Pairing and the connection
    "Pair with your PC" to "अपने PC से जोड़ें",
    "On your PC, open {app}, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi." to
        "अपने PC पर {app} खोलें, फिर Phones, Add a phone। जो QR कोड दिखे उसे स्कैन करें। फ़ोन और PC एक ही Wi-Fi पर होने चाहिए।",
    "Scan the QR code" to "QR कोड स्कैन करें",
    "Scan the QR code on your PC: Phones, Add a phone" to "अपने PC पर QR कोड स्कैन करें: Phones, Add a phone",
    "Pair without the camera" to "कैमरे के बिना जोड़ें",
    "Looking for your PC…" to "आपका PC ढूंढ रहे हैं…",
    "On the same Wi-Fi, with {app} open." to "उसी Wi-Fi पर, {app} खुला हो।",
    "No PC found" to "कोई PC नहीं मिला",
    "Check the PC is on, {app} is open, and both are on the same Wi-Fi. Some routers hide devices from each other: then scan the QR code." to
        "देखें कि PC चालू है, {app} खुला है, और दोनों एक ही Wi-Fi पर हैं। कुछ राउटर डिवाइस को एक-दूसरे से छिपाते हैं: तब QR कोड स्कैन करें।",
    "Look again" to "फिर से ढूंढें",
    "Which PC is yours?" to "आपका PC कौन सा है?",
    "your PC" to "आपका PC",
    "Reaching {pc}…" to "{pc} से जुड़ रहे हैं…",
    "Check {pc} shows the same number, then press Yes on the PC. If the numbers differ, press No there: someone else may be asking." to
        "देखें कि {pc} पर वही नंबर है, फिर PC पर Yes दबाएं। नंबर अलग हों तो वहां No दबाएं: कोई और जोड़ने की कोशिश कर रहा हो सकता है।",
    "This takes a moment." to "इसमें थोड़ा समय लगता है।",
    "Not connected" to "जुड़ा नहीं",
    "Try again" to "फिर कोशिश करें",
    "Pair again" to "फिर से जोड़ें",
    "Cancel" to "रद्द करें",
    "Connected" to "जुड़ गया",
    "Waiting for your deck…" to "आपके डेक का इंतज़ार…",
    "This isn't your PC" to "यह आपका PC नहीं है",
    "That QR code isn't from your PC app. Open Phones, Add a phone on the PC and scan that." to
        "यह QR कोड आपके PC ऐप का नहीं है। PC पर Phones, Add a phone खोलें और वह स्कैन करें।",
)
