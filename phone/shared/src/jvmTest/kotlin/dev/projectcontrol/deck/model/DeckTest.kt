// The phone reads the PC's deck and says what OBS confirmed, as the PC's own Deck does.
package dev.projectcontrol.deck.model

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject

class DeckTest {
    private fun json(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    private val deck = readDeck(
        json(
            """{"type":"deck","id":"d1","profile":"Streaming","profiles":["Streaming","Work"],
            "pages":[{"id":"p1","name":"Main","keys":[
              {"id":"k1","label":"Gameplay","icon":"scene","kind":"scene","needsObs":true,"hold":false,"scene":"Gameplay"},
              {"id":"k2","label":"Mic","icon":"mic","kind":"mute.toggle","needsObs":true,"hold":false,"source":"Mic/Aux","color":"red"},
              {"id":"k3","label":"End","icon":"stop","kind":"stream.stop","needsObs":true,"hold":true},
              {"id":"k4","label":"Intro","icon":"steps","kind":"steps","needsObs":true,"hold":false,"steps":3},
              {"id":"k5","label":"Music","icon":"music","kind":"media","needsObs":false,"hold":false},
              {"id":"k6","label":"More","icon":"folder","kind":"group","needsObs":false,"hold":false,
               "pages":[{"id":"f1","name":"Inside","keys":[]}]},
              {"id":"k7","label":"Chat","icon":"scene","kind":"scene","needsObs":true,"hold":false,"scene":"Just Chatting",
               "slots":{"long_press":{"label":"Break","icon":"scene"},"double_tap":{"label":"Clip","icon":"save"},"shift":{"label":"Game","icon":"stream"}}},
              {"id":"k8","label":"End","icon":"stop","kind":"stream.stop","needsObs":true,"hold":true,
               "slots":{"long_press":{"label":"Break","icon":"scene"}}},
              {"label":"no id, skipped"}
            ]}],"bar":[],"panic":true,"usesObs":true}""",
        ),
    )!!

    private fun key(id: String) = deck.pages[0].keys.first { it.id == id }

    @Test
    fun aKeysOtherJobsAreReadByName() {
        assertEquals("Break", key("k7").longPress)
        assertEquals("Clip", key("k7").doubleTap)
        assertNull(key("k1").longPress)
        assertNull(key("k1").doubleTap)
        assertNull(key("k8").longPress, "a key held to use keeps its long press for that")
    }

    @Test
    fun aKeyThatTakesTurnsShowsWhatItsNextTapRuns() {
        val turns = readDeck(
            json(
                """{"type":"deck","id":"d2","pages":[{"id":"p1","name":"Main","keys":[
                  {"id":"t1","label":"Gameplay","icon":"scene","kind":"scene","needsObs":false,"hold":false,"scene":"Gameplay",
                   "second":{"label":"Chatting","icon":"chat"},
                   "ways":[{"label":"Gameplay","icon":"scene"},{"label":"Chatting","icon":"chat"},{"label":"BRB","icon":"coffee"}]}
                ]}]}""",
            ),
        )!!.pages[0].keys[0]
        assertEquals(3, turns.ways.size)
        val first = json("""{"obs":"connected","scene":"Other"}""")
        assertEquals(turns, turned(turns, first), "the first tap is the key as it is")
        assertEquals("1 of 3", keyState(turns, first).first)
        val third = json("""{"obs":"connected","scene":"Other","turns":{"t1":2}}""")
        assertEquals("BRB", turned(turns, third).label)
        assertEquals("coffee", turned(turns, third).icon)
        assertEquals("t1", turned(turns, third).id, "a tap still goes to the same key")
        assertEquals("3 of 3", keyState(turns, third).first)
        // A turn the PC doesn't know reads as the first; a key's own state comes first
        assertEquals("Gameplay", turned(turns, json("""{"turns":{"t1":9}}""")).label)
        assertEquals("Showing", keyState(turns, json("""{"obs":"connected","scene":"Gameplay","turns":{"t1":1}}""")).first)
        assertEquals(key("k1"), turned(key("k1"), third), "a key without turns stays as it is")
    }

    @Test
    fun onShiftAKeyShowsItsShiftJobAsAPlainTap() {
        val shown = shifted(key("k7"))
        assertEquals("Game", shown.label)
        assertEquals("stream", shown.icon)
        assertNull(shown.longPress)
        assertNull(shown.doubleTap)
        assertNull(shown.scene, "it never says what the tap's scene is doing")
        assertEquals(key("k1"), shifted(key("k1")), "a key with nothing on Shift stays as it is")
    }

    @Test
    fun theDeckIsRead() {
        assertEquals("Streaming", deck.name)
        assertEquals(listOf("Streaming", "Work"), deck.decks)
        assertEquals(8, deck.pages[0].keys.size, "a key without an id is left out")
        assertEquals("Mic/Aux", key("k2").source)
        assertEquals("red", key("k2").color)
        assertEquals(true, key("k3").hold)
        assertEquals("Inside", key("k6").pages[0].name)
        assertNull(readDeck(json("""{"type":"state"}""")))
    }

    @Test
    fun keysSayOnlyWhatObsConfirmed() {
        val offAir = json("""{"obs":"connected","scene":"Gameplay","live":false,"micName":"Mic/Aux","mic":"muted"}""")
        assertEquals("Showing" to Tone.Ok, keyState(key("k1"), offAir))
        assertEquals("Muted" to Tone.Live, keyState(key("k2"), offAir))
        assertEquals("" to Tone.Neutral, keyState(key("k3"), offAir))
        val live = json("""{"obs":"connected","scene":"Gameplay","live":true,"micName":"Mic/Aux","mic":"on"}""")
        assertEquals("On air" to Tone.Live, keyState(key("k1"), live))
        assertEquals("On" to Tone.Ok, keyState(key("k2"), live))
        assertEquals("Live" to Tone.Live, keyState(key("k3"), live))
        assertEquals("3 steps" to Tone.Neutral, keyState(key("k4"), live))
        assertEquals("Folder" to Tone.Neutral, keyState(key("k6"), live))
    }

    @Test
    fun aVerticalSceneKeyFollowsTheVerticalStream() {
        val short = key("k1").copy(kind = "vertical.scene", scene = null, vscene = "Vertical cam")
        val none = json("""{"obs":"connected","scene":"Gameplay","live":true}""")
        assertEquals("" to Tone.Neutral, keyState(short, none))
        val showing = json("""{"obs":"connected","scene":"Gameplay","live":true,"vertical":{"scene":"Vertical cam","live":false}}""")
        assertEquals("Showing" to Tone.Ok, keyState(short, showing))
        val live = json("""{"obs":"connected","scene":"Gameplay","live":false,"vertical":{"scene":"Vertical cam","live":true}}""")
        assertEquals("On air" to Tone.Live, keyState(short, live))
    }

    @Test
    fun pushToTalkSaysTalkingOnlyOnceObsSaysTheMicIsOn() {
        val talk = key("k2").copy(kind = PUSH_TO_TALK)
        val muted = json("""{"obs":"connected","micName":"Mic/Aux","mic":"muted"}""")
        val on = json("""{"obs":"connected","micName":"Mic/Aux","mic":"on"}""")
        assertEquals("Hold to speak" to Tone.Neutral, keyState(talk, muted))
        assertEquals("Talking…" to Tone.Live, keyState(talk, on))
    }

    @Test
    fun theTabletsSnippetsAreTheDecksTypeTextKeys() {
        val typed = deck.copy(pages = listOf(deck.pages[0].copy(keys = deck.pages[0].keys + key("k1").copy(id = "s1", label = "Address", kind = "text"))))
        assertEquals(listOf("Address"), dev.projectcontrol.deck.ui.snippetKeys(typed).map { it.label })
        val calling = deck.copy(pages = listOf(deck.pages[0].copy(keys = deck.pages[0].keys + key("k1").copy(id = "c1", label = "Leave", kind = "teams.leave"))))
        assertEquals(listOf("Leave"), dev.projectcontrol.deck.ui.callKeys(calling).map { it.label })
        // The Meetings deck's keys work in any call; an older deck has one for each app
        val anyCall = deck.copy(pages = listOf(deck.pages[0].copy(keys = calling.pages[0].keys + key("k1").copy(id = "c2", label = "Mute", kind = "call.mute"))))
        assertEquals(listOf("Leave", "Mute"), dev.projectcontrol.deck.ui.callKeys(anyCall).map { it.label })
        assertEquals(emptyList(), dev.projectcontrol.deck.ui.snippetKeys(deck.copy(pages = listOf(deck.pages[0].copy(keys = deck.pages[0].keys.filter { it.kind != "text" })))))
    }

    @Test
    fun obsClosedIsSaidNeverGuessed() {
        val closed = json("""{"obs":"closed"}""")
        assertEquals("OBS is closed" to Tone.Off, keyState(key("k1"), closed))
        assertEquals("OBS is closed" to Tone.Off, keyState(key("k1"), null))
        assertEquals("" to Tone.Neutral, keyState(key("k5"), closed), "a PC key works without OBS")
        val levels = json("""{"obs":"connected","levels":[{"name":"Mic/Aux","muted":false}]}""")
        assertEquals("On" to Tone.Ok, keyState(key("k2"), levels))
    }

    @Test
    fun theJobThePcPicksIsReadOnlyWhenComplete() {
        fun job(text: String) = phoneJobOf(kotlinx.serialization.json.Json.parseToJsonElement(text) as kotlinx.serialization.json.JsonObject)
        assertEquals(PhoneJob.Deck, job("""{"type":"job","job":"deck"}"""))
        assertEquals(PhoneJob.Chat, job("""{"type":"job","job":"chat"}"""))
        assertEquals(PhoneJob.Clock, job("""{"type":"job","job":"clock"}"""))
        assertEquals(PhoneJob.Helper, job("""{"type":"job","job":"helper"}"""))
        assertEquals(PhoneJob.Tally("Gameplay"), job("""{"type":"job","job":"tally","scene":"Gameplay"}"""))
        assertEquals(PhoneJob.Sign("Focus"), job("""{"type":"job","job":"sign","sign":"Focus"}"""))
        assertNull(job("""{"type":"job","job":"tally"}"""), "a tally light needs its scene")
        assertNull(job("""{"type":"job","job":"sign","sign":"<b>hi</b>"}"""), "only the four signs")
        assertNull(job("""{"type":"job","job":"run","program":"cmd"}"""))
    }

    @Test
    fun thePersonsNameColourAndPictureComeFromThePc() {
        fun me(inner: String) = readDeck(json("""{"type":"deck","pages":[],"bar":[],"me":$inner}"""))!!
        val riya = me("""{"name":"Riya","color":"teal","picture":"picture:0123456789abcdef"}""")
        assertEquals("Riya", riya.meName)
        assertEquals("teal", riya.meColor)
        assertEquals("picture:0123456789abcdef", riya.mePicture)
        // Only a picture id; never a path or a link
        assertEquals("", me("""{"name":"Riya","picture":"C:/face.png"}""").mePicture)
        assertEquals("", me("""{"picture":"https://x.example/a.png"}""").mePicture)
        assertEquals("", readDeck(json("""{"type":"deck","pages":[],"bar":[]}"""))!!.meName)
    }

    @Test
    fun aKeyOfAModuleSwitchedOffSaysSo() {
        val off = readDeck(
            json(
                """{"type":"deck","modulesOff":["streaming"],"pages":[{"id":"p","name":"Main","keys":[
                  {"id":"s","label":"BRB","kind":"scene","needsObs":true,"hold":false,"moduleOff":"Streaming"},
                  {"id":"h","label":"Copy","kind":"hotkey","needsObs":false,"hold":false}]}],"bar":[]}""",
            ),
        )!!
        assertEquals(setOf("streaming"), off.modulesOff)
        assertEquals("Module off" to Tone.Off, keyState(off.pages[0].keys[0], null))
        assertEquals("" to Tone.Neutral, keyState(off.pages[0].keys[1], null))
        assertEquals(emptySet<String>(), off.switchesOff, "an older PC sends no page switches")
    }

    @Test
    fun aKeyOfAPageSwitchedOffSaysWhichPage() {
        val off = readDeck(
            json(
                """{"type":"deck","switchesOff":["plan","overlay"],"pages":[{"id":"p","name":"Main","keys":[
                  {"id":"n","label":"Next part","kind":"plan","needsObs":false,"hold":false,"moduleOff":"Show plan","offSays":"Show plan is off"},
                  {"id":"s","label":"BRB","kind":"scene","needsObs":true,"hold":false,"moduleOff":"Streaming","offSays":"Module off"}]}],"bar":[]}""",
            ),
        )!!
        assertEquals(setOf("plan", "overlay"), off.switchesOff)
        assertEquals("Show plan is off" to Tone.Off, keyState(off.pages[0].keys[0], null))
        assertEquals("Module off" to Tone.Off, keyState(off.pages[0].keys[1], null))
    }
}
