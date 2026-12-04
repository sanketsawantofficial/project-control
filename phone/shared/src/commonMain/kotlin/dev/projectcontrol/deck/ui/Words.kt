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
    BATTERY.matchEntire(english)?.let { return "फ़ोन की बैटरी ${it.groupValues[1]}%: चार्जर लगाएँ" }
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
private val BATTERY = Regex("Phone battery (\\d+)%: plug it in")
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
    "Long press" to "देर तक दबाएँ",
    "Two taps" to "दो बार टैप",
    "Shift" to "शिफ़्ट",
    "The next tap runs a key's Shift job" to "अगला टैप कुंजी का शिफ़्ट काम चलाएगा",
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
    "Stop the sound" to "आवाज़ रोकें",
    "Stop all" to "सब रोकें",
    "Now playing" to "अभी बज रहा है",
    "Playing" to "बज रहा है",
    "Starting…" to "शुरू हो रहा है…",
    "No sounds yet. Add them on your PC: Sounds, Add a sound." to "अभी कोई आवाज़ नहीं। अपने PC पर जोड़ें: Sounds, Add a sound।",
    "Waiting for chat…" to "चैट का इंतज़ार…",
    "Language" to "भाषा",
    "Key size" to "बटन का आकार",
    "Large" to "बड़ा",
    "Medium" to "मध्यम",
    "Small" to "छोटा",
    "List" to "सूची",
    "Tally light: this phone shows whether this scene is on air, ready or recording" to "टैली लाइट: यह फ़ोन बताता है कि यह सीन ऑन एयर, तैयार या रिकॉर्ड हो रहा है",
    "NO LINK" to "कनेक्शन नहीं",
    "In a meeting" to "मीटिंग में",
    "Focus" to "काम में व्यस्त",
    "Free" to "खाली",
    "Back soon" to "जल्द लौटूंगा",
    "Desk sign" to "डेस्क साइन",
    "Test mode" to "टेस्ट मोड",
    "Test mode: only you hear sounds" to "टेस्ट मोड: आवाज़ सिर्फ़ आपको सुनाई देती है",
    "Turn off" to "बंद करें",
    "On a break" to "ब्रेक पर",
    "Transition" to "ट्रांज़िशन",
    "Panic in the bar" to "बार में पैनिक",
    "Open mic settings" to "माइक सेटिंग्स खोलें",
    "The mic's settings are open in OBS, on your PC" to "माइक की सेटिंग्स आपके PC पर OBS में खुली हैं",
    "OBS has no mic set up" to "OBS में कोई माइक सेट नहीं है",
    "Left" to "बाएँ",
    "Right" to "दाएँ",
    "Switching…" to "बदल रहे हैं…",
    "Muting…" to "म्यूट हो रहा है…",
    "Showing…" to "दिखा रहे हैं…",
    "Working…" to "हो रहा है…",
    "I'm back" to "मैं वापस हूँ",
    "Test mode on: only you hear sounds" to "टेस्ट मोड चालू: आवाज़ सिर्फ़ आपको सुनाई देती है",
    "Test mode off: viewers hear sounds" to "टेस्ट मोड बंद: दर्शक आवाज़ सुनते हैं",
    "Work" to "काम",
    "Desk sign off" to "डेस्क साइन बंद",
    "Desk sign: this phone tells the room whether to come in" to "डेस्क साइन: यह फ़ोन कमरे को बताता है कि अंदर आ सकते हैं या नहीं",
    "Text size" to "अक्षरों का आकार",
    "Pages on this phone" to "इस फ़ोन पर पेज",
    "hidden" to "छिपा",
    "Earlier" to "पहले",
    "Later" to "बाद में",
    "Show" to "दिखाएँ",
    "Hide" to "छिपाएँ",
    "All" to "सब",
    "Questions" to "सवाल",
    "Paid" to "पेड",
    "Mentions" to "आपका नाम",
    "Quiet" to "शांत",
    "new" to "नए",
    "Pinned" to "पिन किया",
    "Pin" to "पिन करें",
    "Unpin" to "पिन हटाएँ",
    "Hidden on this phone" to "इस फ़ोन पर छिपाया",
    "Nothing here yet" to "अभी यहाँ कुछ नहीं",
    "Skip" to "छोड़ें",
    "Plan" to "प्लान",
    "Drag" to "खींचें",
    "Fine" to "बारीक",
    "Normal" to "सामान्य",
    "Fast" to "तेज़",
    "Effects: Auto picks Light on a slow phone" to "इफ़ेक्ट: धीमे फ़ोन पर ऑटो हल्का चुनता है",
    "Auto" to "ऑटो",
    "Full" to "पूरा",
    "Light" to "हल्का",
    "Focus: a ring counts down your block; when it ends it asks Done?, quietly." to "फ़ोकस: एक घेरा आपका समय गिनता है; खत्म होने पर चुपचाप पूछता है: हो गया?",
    "Done?" to "हो गया?",
    "Your block is over." to "आपका समय पूरा हुआ।",
    "Take a 5-minute break" to "5 मिनट का ब्रेक लें",
    "Another block" to "एक और ब्लॉक",
    "Finish" to "खत्म करें",
    "Break" to "ब्रेक",
    "Stop" to "रोकें",
    "Over by" to "समय से ज़्यादा:",
    "Add a part" to "हिस्सा जोड़ें",
    "Part" to "हिस्सा",
    "Start the show" to "शो शुरू करें",
    "No scene" to "कोई सीन नहीं",
    "Reminder: a buzz every few minutes" to "याद दिलाना: हर कुछ मिनट में कंपन",
    "1 minute left" to "1 मिनट बाकी",
    "Time's up" to "समय पूरा",
    "Reminder" to "याद दिलाना",
    "Next" to "आगे",
    "Your keys" to "आपकी कीज़",
    "The bar" to "नीचे की पट्टी",
    "Tap a key to use it. It lights up only once OBS says it worked." to "की इस्तेमाल करने के लिए टैप करें। यह तभी जलती है जब OBS बताए कि काम हो गया।",
    "Mic, the keys you pin, and Undo stay at the bottom on every page." to "माइक, आपकी पिन की हुई कीज़ और वापस हर पेज पर नीचे रहते हैं।",
    "Panic hides your stream at once. Undo brings everything back." to "पैनिक आपकी स्ट्रीम तुरंत छिपाता है। वापस सब कुछ लौटा देता है।",
    "Preview" to "प्रीव्यू",
    "Preview first" to "पहले प्रीव्यू",
    "Waiting for a picture…" to "तस्वीर का इंतज़ार…",
    "A small picture about every 2 seconds, only while this page is open. It stays on your Wi-Fi." to "हर 2 सेकंड में एक छोटी तस्वीर, सिर्फ़ जब यह पेज खुला हो। यह आपके Wi-Fi पर ही रहती है।",
    "REC" to "रिकॉर्डिंग",
    "Ready" to "तैयार",
    "The phone can't reach your PC, so it can't say what's on air." to "फ़ोन आपके PC तक नहीं पहुंच रहा, इसलिए बता नहीं सकता कि ऑन एयर क्या है।",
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
    "All clear" to "सब ठीक है",
    "Hiding…" to "छिपा रहे हैं…",
    "Hidden" to "छिप गया",
    "Some didn't hide" to "कुछ नहीं छिपे",
    "Done" to "हो गया",
    "Didn't work" to "नहीं हुआ",
    "Bring back" to "वापस लाएं",
    "Undo all" to "सब वापस लें",
    "Hide the stream now?" to "अभी स्ट्रीम छिपाएं?",
    "Hide it" to "छिपाएं",
    "Fix the safe ones" to "सुरक्षित वाले ठीक करें",
    "Checks passed" to "जांच पास",
    "Windows pop-ups: turn on Do not disturb so they don't show on stream." to
        "Windows पॉप-अप: Do not disturb चालू करें ताकि वे स्ट्रीम पर न दिखें।",
    "Count down" to "उलटी गिनती",
    "Go live" to "लाइव जाएं",
    "Going live in" to "लाइव होने में",
    "Going live…" to "लाइव हो रहे हैं…",
    "Waiting for OBS to say you're on air." to "OBS के ऑन एयर बताने का इंतज़ार।",
    "Open OBS on your PC, then try again." to "अपने PC पर OBS खोलें, फिर कोशिश करें।",
    "Close" to "बंद करें",
    "Your mic is on." to "आपका माइक चालू है।",
    "Your mic is muted." to "आपका माइक म्यूट है।",
    "Your real OBS, not practice mode." to "आपका असली OBS, अभ्यास मोड नहीं।",
    "The replay buffer is on: Clip will save." to "रीप्ले बफ़र चालू है: क्लिप सेव होगी।",
    "The replay buffer is off, so Clip won't save." to "रीप्ले बफ़र बंद है, इसलिए क्लिप सेव नहीं होगी।",
    "This is practice mode: the stand-in OBS, not your real one." to "यह अभ्यास मोड है: असली नहीं, नकली OBS।",
    // Pairing and the connection
    "Pair with your PC" to "अपने PC से जोड़ें",
    "On your PC, open {app}, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi." to
        "अपने PC पर {app} खोलें, फिर Phones, Add a phone। जो QR कोड दिखे उसे स्कैन करें। फ़ोन और PC एक ही Wi-Fi पर होने चाहिए।",
    "Scan the QR code" to "QR कोड स्कैन करें",
    "Scan the QR code on your PC: Phones, Add a phone" to "अपने PC पर QR कोड स्कैन करें: Phones, Add a phone",
    "Pair without the camera" to "कैमरे के बिना जोड़ें",
    "Skip for now" to "अभी छोड़ें",
    "Bar keys on this phone (up to 2)" to "इस फ़ोन की बार की कुंजियां (2 तक)",
    "on the bar" to "बार पर",
    "Use the PC's pins" to "PC की पिन इस्तेमाल करें",
    "A look around" to "एक झलक",
    "Your keys show here once the phone is paired. These are an example: they do nothing." to
        "फ़ोन जुड़ने के बाद आपकी कुंजियां यहां दिखेंगी। ये बस उदाहरण हैं: इनसे कुछ नहीं होता।",
    "This is an example key. Pair with your PC to use your own." to
        "यह एक उदाहरण कुंजी है। अपनी कुंजियां इस्तेमाल करने के लिए अपने PC से जोड़ें।",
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
    // Look › This phone (modules 49 and 55)
    "Buzz when I tap" to "टैप पर कंपन",
    "Lock to upright" to "सीधा ही रखें",
    "Hide the phone's bars (swipe from the edge to see them)" to "फ़ोन की पट्टियाँ छिपाएँ (देखने के लिए किनारे से स्वाइप करें)",
    "Keep the screen on" to "स्क्रीन चालू रखें",
    "While connected" to "जुड़े रहने तक",
    "While live" to "लाइव रहने तक",
    "Phone's setting" to "फ़ोन की सेटिंग",
    "Dim after a minute without a tap" to "एक मिनट बिना टैप के बाद धीमी करें",
    "This phone's name on the PC" to "PC पर इस फ़ोन का नाम",
    "Rename" to "नाम बदलें",
    "Unpair this phone" to "इस फ़ोन को अलग करें",
    "Unpair? You'll scan the QR code again to use it." to "अलग करें? फिर से इस्तेमाल करने के लिए QR कोड दोबारा स्कैन करें।",
    "Unpair" to "अलग करें",
    "Unpaired" to "अलग किया गया",
)
