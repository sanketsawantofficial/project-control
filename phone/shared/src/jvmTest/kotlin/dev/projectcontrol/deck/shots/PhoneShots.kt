// Pictures of the phone's screens for the website and the help pages, drawn from the
// app's own Compose code on this computer. Runs only when asked:
//   gradle -p phone :shared:jvmTest --tests '*PhoneShots*' -Ddeck.shots=<folder>
package dev.projectcontrol.deck.shots

import androidx.compose.runtime.Composable
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.Density
import dev.projectcontrol.deck.chat.ChatLine
import dev.projectcontrol.deck.model.readDeck
import dev.projectcontrol.deck.ui.DeckScreen
import dev.projectcontrol.deck.ui.Season
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import org.jetbrains.skia.EncodedImageFormat
import java.io.File
import kotlin.test.Test

class PhoneShots {
    // The pictures in the same type the Android app uses (plan 4.19), from the PC app's copy
    private fun usePlex() {
        val fonts = File("../../pc/app/ui/fonts")
        if (!fonts.isDirectory) return
        fun plex(file: String, weight: androidx.compose.ui.text.font.FontWeight) =
            androidx.compose.ui.text.platform.Font(File(fonts, file), weight)
        dev.projectcontrol.deck.ui.AppFonts.sans = androidx.compose.ui.text.font.FontFamily(
            plex("IBMPlexSans-Regular.ttf", androidx.compose.ui.text.font.FontWeight.Normal),
            plex("IBMPlexSans-Medium.ttf", androidx.compose.ui.text.font.FontWeight.Medium),
            plex("IBMPlexSans-SemiBold.ttf", androidx.compose.ui.text.font.FontWeight.SemiBold),
        )
    }

    private val folder = System.getProperty("deck.shots").orEmpty()

    private fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    private val deck = readDeck(
        json(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming", "Meetings", "Work"], "panic": true,
             "me": {"name": "Riya", "color": "teal"},
             "pages": [
              {"id": "p1", "name": "Scenes", "keys": [
                {"id": "k1", "label": "Starting soon", "icon": "scene", "kind": "scene", "scene": "Starting soon", "needsObs": true},
                {"id": "k2", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true, "color": "purple"},
                {"id": "k3", "label": "Just chatting", "icon": "camera", "kind": "scene", "scene": "Just chatting", "needsObs": true},
                {"id": "k4", "label": "Mic", "icon": "mic", "kind": "mute.toggle", "source": "Mic/Aux", "needsObs": true},
                {"id": "k5", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true, "color": "teal"},
                {"id": "k6", "label": "Next part", "icon": "clock", "kind": "plan.next"},
                {"id": "k7", "label": "Break", "icon": "clock", "kind": "break.timer", "needsObs": true, "color": "orange"},
                {"id": "k8", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true},
                {"id": "k9", "label": "Go live", "icon": "stream", "kind": "stream.start", "needsObs": true, "hold": true}
              ]},
              {"id": "p2", "name": "Work", "keys": [
                {"id": "w1", "label": "Copy", "icon": "copy", "kind": "work.copy", "iconOnly": true}
              ]}
             ],
             "bar": [], "plan": [{"name": "Intro", "minutes": 5}, {"name": "Ranked games", "minutes": 60}]}
            """,
        ),
    )!!

    /** Another deck in use: its name and its one page of keys, as (label, icon, kind, colour). */
    private fun deckOf(name: String, keys: List<List<String>>, extra: String = "", obs: Boolean = false): dev.projectcontrol.deck.model.Deck {
        val items = keys.mapIndexed { i, (label, icon, kind, colour) ->
            """{"id": "x$i", "label": "$label", "icon": "$icon", "kind": "$kind", "color": "$colour"$extra}"""
        }.joinToString(",")
        return readDeck(
            json(
                """{"type": "deck", "id": "d2", "profile": "$name", "profiles": ["Streaming", "Meetings", "Work"], "panic": $obs, "usesObs": $obs,
                 "pages": [{"id": "p1", "name": "$name", "keys": [$items]}], "bar": []}""",
            ),
        )!!
    }

    private val live = json(
        """
        {"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux",
         "scenes": ["Starting soon", "Gameplay", "Just chatting", "BRB"], "recording": true,
         "levels": [{"which": "mic", "name": "Mic/Aux", "muted": false, "volume": 82}, {"which": "desktop", "name": "Desktop Audio", "muted": false, "volume": 45}],
         "keyWords": {"k6": {"text": "42:10 · Ranked games", "tone": "on"}}}
        """,
    )

    /** 360 x 740 dp at 2x: an ordinary phone. The small check uses 360 x 640 (build guide, section 10). */
    private val noObs = json("""{"type": "state", "obs": "closed", "usesObs": false}""")

    private fun shoot(name: String, high: Int = 740, wide: Int = 360, content: @Composable () -> Unit) {
        if (folder.isEmpty()) return
        usePlex()
        Season.pinned = 7 to 15 // a summer day: the pictures stay plain in December
        val scene = ImageComposeScene(wide * 2, high * 2, Density(2f), content = content)
        try {
            scene.render(0) // effects run after the first frame
            val image = scene.render(1_000_000_000)
            val png = image.encodeToData(EncodedImageFormat.PNG)!!.bytes
            File(folder).mkdirs()
            File(folder, "$name.png").writeBytes(png)
        } finally {
            scene.close()
        }
    }

    /** The watch (a 227 dp round screen, and the smallest, 192), top of the list and scrolled. */
    @Test
    fun watch() {
        fun key(id: String, label: String, icon: String, words: String = "", tone: dev.projectcontrol.deck.model.Tone = dev.projectcontrol.deck.model.Tone.Neutral, bar: Boolean = false, level: Int? = null) =
            dev.projectcontrol.deck.watch.WatchKey(id, label, icon, words, tone, bar, level)
        val on = dev.projectcontrol.deck.watch.WatchDeck(
            connected = true, live = true, micMuted = false, hasPanic = true, note = null, warning = null,
            keys = listOf(
                key("a", "Starting soon", "scene"), key("b", "Gameplay", "gamepad", "On air", dev.projectcontrol.deck.model.Tone.Live),
                key("c", "Save clip", "scissors"), key("d", "Desktop Audio", "sound", bar = true, level = 80),
            ),
        )
        val waiting = dev.projectcontrol.deck.watch.WatchDeck.Waiting
        val screens = listOf(
            Triple("on", on, false), Triple("muted", on.copy(live = false, micMuted = true, warning = "You're talking, but your mic is muted"), false),
            Triple("hindi", on.copy(language = dev.projectcontrol.deck.ui.Language.Hindi), false),
            Triple("reaching", waiting, false), Triple("no-pc", waiting.copy(paired = true, trying = false), false), Triple("no-phone", waiting, true),
        )
        for (size in listOf(227, 192)) for ((name, deck, noPhone) in screens) {
            shoot("watch-$name-$size", high = size, wide = size) {
                androidx.compose.foundation.layout.Box(androidx.compose.ui.Modifier.clip(androidx.compose.foundation.shape.CircleShape)) {
                    dev.projectcontrol.deck.ui.WatchScreen(deck, noPhone) { _, _ -> }
                }
            }
        }
        shoot("watch-list", high = 560, wide = 227) { dev.projectcontrol.deck.ui.WatchScreen(on, false) { _, _ -> } }
    }

    /** Phones, a foldable and a tablet, upright and on their side (plan 4.2), in dp. */
    private val sizes = listOf(
        "small" to (320 to 568), "normal" to (360 to 800), "pixel" to (393 to 873),
        "large" to (412 to 915), "tall" to (480 to 1000), "fold" to (673 to 841), "tablet" to (800 to 1280),
    )

    @Test
    fun everySize() {
        for ((name, size) in sizes) {
            val (w, h) = size
            shoot("size-$name", high = h, wide = w) { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
            shoot("size-$name-side", high = w, wide = h) { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        }
    }

    /** The key styles the PC can pick (plan 4.5): Soft is phone-deck; these are the others. */
    @Test
    fun keyStyles() {
        for (style in listOf("solid", "outline")) {
            dev.projectcontrol.deck.ui.Midnight.follow(
                kotlinx.serialization.json.Json.parseToJsonElement("""{"contrast":"normal","keyStyle":"$style"}""") as kotlinx.serialization.json.JsonObject,
            )
            shoot("small-keys-$style") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        }
        dev.projectcontrol.deck.ui.Midnight.follow(null)
    }

    /** Light (plan 4.20): the deck and pairing on the Light look. */
    @Test
    fun light() {
        dev.projectcontrol.deck.ui.Midnight.useDay(true)
        try {
            shoot("small-light") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        } finally {
            dev.projectcontrol.deck.ui.Midnight.useDay(false)
        }
    }

    @Test
    fun screens() {
        // The name from product.toml, never typed
        val app = Regex("(?m)^APP_NAME = \"([^\"]+)\"").find(java.io.File("../../product.toml").readText())!!.groupValues[1]
        shoot("phone-pair") {
            dev.projectcontrol.deck.ui.PairScreen(
                app, "Pair with your PC",
                "On your PC, open $app, then Phones, Add a phone. Scan the QR code it shows. Your phone and PC must be on the same Wi-Fi.",
                "Scan the QR code", {}, "Pair without the camera", {}, "Skip for now", {},
            )
        }
        // The first screen, once, before pairing (plan 6.73)
        // The scanner's frame, with the page's colour where the camera's picture is
        shoot("small-scan") { dev.projectcontrol.deck.ui.ScanScreen({}) }
        shoot("small-sample") { dev.projectcontrol.deck.ui.SampleScreen(app) {} }
        shoot("small-hand") {
            dev.projectcontrol.deck.ui.HandScreen(
                false, {}, dev.projectcontrol.deck.ui.KeySize.Medium, {}, false, {},
                dev.projectcontrol.deck.ui.ScreenOn.Connected, {}, {}, {},
            )
        }
        shoot("small-welcome") { dev.projectcontrol.deck.ui.WelcomeScreen(app, {}, {}) }
        shoot("phone-deck") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
        // The person's own picture from the PC (plan 5.3), round beside the deck's name
        val face = java.awt.image.BufferedImage(96, 96, java.awt.image.BufferedImage.TYPE_INT_ARGB)
        for (x in 0 until 96) for (y in 0 until 96) face.setRGB(x, y, (0xFF shl 24) or ((120 + x) shl 16) or ((80 + y) shl 8) or (230 - x / 2))
        val bytes = java.io.ByteArrayOutputStream().also { javax.imageio.ImageIO.write(face, "png", it) }.toByteArray()
        dev.projectcontrol.deck.ui.KeyPictures.add("00112233aabbccdd", java.util.Base64.getEncoder().encodeToString(bytes))
        val withPicture = deck.copy(mePicture = "picture:00112233aabbccdd")
        shoot("small-me-picture") { DeckScreen(withPicture, live, onPress = {}, onPanic = {}) }
        shoot("small-me-picture-side", high = 360, wide = 740) { DeckScreen(withPicture, live, onPress = {}, onPanic = {}) }
        // The journey (plan 3.6): the link lost mid-stream; the phone tries again every 3 s
        shoot("small-lost", high = 640) {
            dev.projectcontrol.deck.ui.PairScreen(app, "Not connected", "Lost the PC. Your stream carries on.", "Try again", {}, "Pair again", {}, icon = "studio")
        }
        // On its side (plan 4.43): the buttons beside the words, never under the bottom edge
        shoot("small-reconnecting-side", high = 336, wide = 804) {
            dev.projectcontrol.deck.ui.PairScreen(
                app, "Reconnecting…", "Can't reach the PC. Check it's on and on the same Wi-Fi.\n\nTrying again by itself. You don't have to do anything.", "Try again", {}, "Pair again", {}, icon = "studio",
                link = dev.projectcontrol.deck.ui.CABLE_LINK, checks = dev.projectcontrol.deck.ui.NOT_CONNECTED_CHECKS,
            )
        }
        shoot("small-lost-side", high = 336, wide = 804) { dev.projectcontrol.deck.ui.LostPc(deck, "", {}, {}) }
        shoot("small-helper-side", high = 336, wide = 804) {
            dev.projectcontrol.deck.ui.HelperScreen(live, mapOf("mic_guard" to "You're talking, but your mic is muted"), true, {}, {}, {}, {}, {}, {}) {}
        }
        shoot("phone-guard") {
            DeckScreen(
                deck,
                live,
                onPress = {},
                onPanic = {},
                alerts = mapOf("mic_guard" to "You're talking, but your mic is muted"),
            )
        }
        shoot("phone-chat") {
            DeckScreen(
                deck,
                live,
                onPress = {},
                onPanic = {},
                jobChat = true,
                chat = listOf(
                    ChatLine("pixel_pat", "that clutch was unreal", "#B49CFF"),
                    ChatLine("Asha K", "what headset do you use?", "#7FAEFF", "youtube"),
                    ChatLine("ravi_plays", "first time here, hi!", "#4FD8C8", "kick"),
                    ChatLine("nightowl", "gg", "#FFA266"),
                    ChatLine("Meera", "Super Chat: keep it up!", "#FF8FCF", "youtube", paid = true),
                ),
            )
        }
        shoot("phone-panic") {
            dev.projectcontrol.deck.ui.PanicSheet(
                listOf(
                    dev.projectcontrol.deck.ui.PanicItem(0, "Cut to BRB", true),
                    dev.projectcontrol.deck.ui.PanicItem(1, "Muted Mic/Aux", true),
                    dev.projectcontrol.deck.ui.PanicItem(2, "Hid Webcam", true),
                ),
                onBringBack = {}, onTryAgain = {}, onUndoAll = {}, onDone = {}, live = true,
            )
        }
        shoot("phone-check") {
            dev.projectcontrol.deck.ui.CheckScreen(
                "Streaming",
                listOf(
                    dev.projectcontrol.deck.ui.CheckItem("mic", "Your mic is muted", "unmute", "Unmute"),
                    dev.projectcontrol.deck.ui.CheckItem("scene", "BRB is on air", "scene", "Cut to Starting soon"),
                ),
                listOf("OBS Studio is connected", "Mic Guard is on", "12 GB free where OBS records"),
                dev.projectcontrol.deck.ui.GoLive.Checking, 3, {}, {}, {}, {}, {}, {},
            )
        }
        shoot("phone-plan") {
            androidx.compose.foundation.layout.Column(
                androidx.compose.ui.Modifier.fillMaxSize().background(dev.projectcontrol.deck.ui.Midnight.bg).padding(16.dp),
            ) {
                dev.projectcontrol.deck.ui.PlanPage(
                    listOf(
                        dev.projectcontrol.deck.ui.Part("Starting soon", 5, "Starting soon"),
                        dev.projectcontrol.deck.ui.Part("Ranked games", 60, "Gameplay"),
                        dev.projectcontrol.deck.ui.Part("Chat and goodbye", 10, "Just chatting"),
                    ),
                    dev.projectcontrol.deck.ui.PlanRun(1, 0), 17 * 60_000L + 50_000,
                    listOf("Starting soon", "Gameplay", "Just chatting", "BRB"), 30,
                    {}, {}, {}, {}, {}, androidx.compose.ui.Modifier.weight(1f),
                )
            }
        }
        val sounds = listOf("Airhorn", "Drumroll", "Applause", "Sad trombone", "Wow", "Boo").mapIndexed { i, name ->
            dev.projectcontrol.deck.ui.BoardSound("s$i", name)
        }
        shoot("phone-sounds") { DeckScreen(deck, live, onPress = {}, onPanic = {}, sounds = sounds, opensOn = "sounds") }
        shoot("phone-look") { DeckScreen(deck, live, onPress = {}, onPanic = {}, opensOn = "look") }
        shoot("phone-levels") { DeckScreen(deck, live, onPress = {}, onPanic = {}, opensOn = "levels") }
        shoot("phone-focus") { DeckScreen(deck, live, onPress = {}, onPanic = {}, opensOn = "focus") }
        val meetings = deckOf(
            "Meetings",
            listOf(
                listOf("Mute", "mic", "app.keys", "purple"), listOf("Camera", "camera", "app.keys", "indigo"),
                listOf("Raise hand", "hand", "app.keys", "teal"), listOf("Share screen", "present", "app.keys", ""),
                listOf("Leave call", "leave", "app.keys", "orange"), listOf("Busy sign", "sign", "sign.set", ""),
                listOf("Push to talk", "mic", "mic.push_to_talk", ""), listOf("Notes", "note", "app", "sand"),
            ),
        )
        shoot("phone-meetings") { DeckScreen(meetings, noObs, onPress = {}, onPanic = {}) }
        val work = deckOf(
            "Work",
            listOf(
                listOf("Snap left", "snapLeft", "window.left", ""), listOf("Snap right", "snapRight", "window.right", ""),
                listOf("Next desktop", "desktop", "window.desktop", ""), listOf("Play / pause", "play", "media.play", "teal"),
                listOf("Email sign-off", "text", "type.text", "purple"), listOf("Lock PC", "lock", "lock", "orange"),
                listOf("Calculator", "calculator", "app", ""), listOf("Volume up", "volumeUp", "media.volume_up", ""),
            ),
        )
        shoot("phone-work") { DeckScreen(work, noObs, onPress = {}, onPanic = {}) }
        val vertical = deckOf(
            "Vertical",
            listOf(
                listOf("V: Gameplay", "vertical", "vertical.scene", "purple"), listOf("V: Just chatting", "vertical", "vertical.scene", ""),
                listOf("V: Go live", "stream", "vertical.stream.start", ""), listOf("V: Save clip", "scissors", "vertical.replay.save", "teal"),
                listOf("V: Record", "record", "vertical.record.toggle", ""), listOf("Gameplay", "scene", "scene", ""),
            ),
            extra = ""","needsObs": true""",
            obs = true,
        )
        shoot("phone-vertical") { DeckScreen(vertical, live, onPress = {}, onPanic = {}) }
        shoot("phone-hindi") {
            androidx.compose.runtime.CompositionLocalProvider(dev.projectcontrol.deck.ui.LocalLanguage provides dev.projectcontrol.deck.ui.Language.Hindi) {
                DeckScreen(deck, live, onPress = {}, onPanic = {}, language = dev.projectcontrol.deck.ui.Language.Hindi)
            }
        }
        val picture = { colour: Long ->
            val image = androidx.compose.ui.graphics.ImageBitmap(320, 180)
            androidx.compose.ui.graphics.Canvas(image).drawRect(
                0f, 0f, 320f, 180f,
                androidx.compose.ui.graphics.Paint().apply { color = androidx.compose.ui.graphics.Color(colour) },
            )
            image
        }
        shoot("phone-preview") {
            DeckScreen(
                deck, live, onPress = {}, onPanic = {}, previewOpen = true,
                programPicture = "Gameplay" to picture(0xFF3B2F6B), previewPicture = "Just chatting" to picture(0xFF1F4D57),
            )
        }
        shoot("phone-list") { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = dev.projectcontrol.deck.ui.KeySize.List) }
        // Small phones (module 59): the smallest the app supports, each key size
        for (size in dev.projectcontrol.deck.ui.KeySize.entries) {
            shoot("small-${size.name.lowercase()}", high = 640) { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = size) }
        }
        shoot("small-guard", high = 640) {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, alerts = mapOf("mic_guard" to "You're talking, but your mic is muted"))
        }
        // Fewer pop-ups (plan 5.5): the key that failed says so, and the note in the top line why
        shoot("small-note", high = 640) {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, toast = "OBS said no: the replay buffer is off", keyWords = mapOf("k5" to "Didn't work"))
        }
        // 200% text as Android gives it, the way EverySizeTest checks it
        shoot("small-big-text", high = 640) {
            dev.projectcontrol.deck.ui.AtTextSize(200) { DeckScreen(deck, live, onPress = {}, onPanic = {}, textSize = 200) }
        }
        // The dock with two tools (plan 5.8), and on its side with the rail on the left
        val withTools = dev.projectcontrol.deck.ui.PhoneOptions(dockTools = listOf("sounds", "levels"))
        shoot("small-dock", high = 640) { DeckScreen(deck, live, onPress = {}, onPanic = {}, sounds = sounds, options = withTools) }
        shoot("small-dock-side", high = 360, wide = 740) {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, sounds = sounds, options = withTools, panicLeft = true)
        }
        // The fullest dock: the mic, two pins, two tools, and Undo right after Panic
        val pinsTwo = dev.projectcontrol.deck.ui.PageLayout(bar = deck.pages.first().keys.take(2).map { it.id })
        val afterPanic = kotlinx.serialization.json.JsonObject(live + ("canUndo" to kotlinx.serialization.json.JsonPrimitive(true)))
        shoot("small-dock-full", high = 640) {
            DeckScreen(deck, afterPanic, onPress = {}, onPanic = {}, sounds = sounds, options = withTools, pageLayout = pinsTwo)
        }
        shoot("small-dock-full-side", high = 360, wide = 740) {
            DeckScreen(deck, afterPanic, onPress = {}, onPanic = {}, sounds = sounds, options = withTools, pageLayout = pinsTwo)
        }
    }
}
