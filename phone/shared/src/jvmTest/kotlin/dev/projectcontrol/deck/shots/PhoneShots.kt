// Pictures of the phone's screens for the website and the help pages, drawn from the
// app's own Compose code on this computer. Runs only when asked:
//   gradle -p phone :shared:jvmTest --tests '*PhoneShots*' -Ddeck.shots=<folder>
package dev.projectcontrol.deck.shots

import androidx.compose.runtime.Composable
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.Density
import dev.projectcontrol.deck.chat.ChatLine
import dev.projectcontrol.deck.model.readDeck
import dev.projectcontrol.deck.ui.DeckScreen
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import org.jetbrains.skia.EncodedImageFormat
import java.io.File
import kotlin.test.Test

class PhoneShots {
    private val folder = System.getProperty("deck.shots").orEmpty()

    private fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    private val deck = readDeck(
        json(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming", "Meetings", "Work"], "panic": true,
             "pages": [
              {"id": "p1", "name": "Scenes", "keys": [
                {"id": "k1", "label": "Starting soon", "icon": "scene", "kind": "scene", "scene": "Starting soon", "needsObs": true},
                {"id": "k2", "label": "Gameplay", "icon": "game", "kind": "scene", "scene": "Gameplay", "needsObs": true, "color": "purple"},
                {"id": "k3", "label": "Just chatting", "icon": "camera", "kind": "scene", "scene": "Just chatting", "needsObs": true},
                {"id": "k4", "label": "Mic", "icon": "mic", "kind": "mute.toggle", "source": "Mic/Aux", "needsObs": true},
                {"id": "k5", "label": "Save clip", "icon": "clip", "kind": "replay.save", "needsObs": true, "color": "teal"},
                {"id": "k6", "label": "Next part", "icon": "clock", "kind": "plan.next"},
                {"id": "k7", "label": "Break", "icon": "clock", "kind": "break.timer", "needsObs": true, "color": "orange"},
                {"id": "k8", "label": "Record", "icon": "record", "kind": "record.toggle", "needsObs": true},
                {"id": "k9", "label": "Go live", "icon": "live", "kind": "stream.start", "needsObs": true, "hold": true}
              ]}
             ],
             "bar": [], "plan": [{"name": "Intro", "minutes": 5}, {"name": "Ranked games", "minutes": 60}]}
            """,
        ),
    )!!

    private val live = json(
        """
        {"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "micName": "Mic/Aux",
         "scenes": ["Starting soon", "Gameplay", "Just chatting", "BRB"], "recording": true,
         "keyWords": {"k6": {"text": "42:10 · Ranked games", "tone": "on"}}}
        """,
    )

    /** 360 x 760 dp at 2x: an ordinary phone. The small check uses 360 x 640 (build guide, section 10). */
    private fun shoot(name: String, high: Int = 760, content: @Composable () -> Unit) {
        if (folder.isEmpty()) return
        val scene = ImageComposeScene(720, high * 2, Density(2f), content = content)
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

    @Test
    fun screens() {
        shoot("phone-deck") { DeckScreen(deck, live, onPress = {}, onPanic = {}) }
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
        shoot("phone-list") { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = dev.projectcontrol.deck.ui.KeySize.List) }
        // Small phones (module 59): the smallest the app supports, each key size
        for (size in dev.projectcontrol.deck.ui.KeySize.entries) {
            shoot("small-${size.name.lowercase()}", high = 640) { DeckScreen(deck, live, onPress = {}, onPanic = {}, keySize = size) }
        }
        shoot("small-guard", high = 640) {
            DeckScreen(deck, live, onPress = {}, onPanic = {}, alerts = mapOf("mic_guard" to "You're talking, but your mic is muted"))
        }
        shoot("small-big-text", high = 640) { DeckScreen(deck, live, onPress = {}, onPanic = {}, textSize = 200) }
    }
}
