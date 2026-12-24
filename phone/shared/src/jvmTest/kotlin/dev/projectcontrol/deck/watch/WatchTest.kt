package dev.projectcontrol.deck.watch

import dev.projectcontrol.deck.model.Tone
import dev.projectcontrol.deck.model.readDeck
import dev.projectcontrol.deck.ui.Language
import dev.projectcontrol.deck.ui.translate
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** The watch deck (owner's pick, 16 Dec): what the phone sends the watch, and what the watch may press. */
class WatchTest {
    private fun json(text: String) = Json.parseToJsonElement(text).jsonObject

    private val deck = readDeck(
        json(
            """
            {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true,
             "pages": [{"id": "p1", "name": "Scenes", "keys": [
               {"id": "k1", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "needsObs": true},
               {"id": "k2", "label": "More", "icon": "folder", "kind": "group", "pages": [{"id": "p9", "name": "In", "keys": []}]},
               {"id": "k3", "label": "End stream", "icon": "stop", "kind": "stream.stop", "hold": true, "needsObs": true},
               {"id": "k4", "label": "Dropped", "icon": "chart", "kind": "number.dropped", "needsObs": true},
               {"id": "k5", "label": "Music", "icon": "volume", "kind": "volume.slider", "source": "Music", "needsObs": true},
               {"id": "k6", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "needsObs": true},
               {"id": "k7", "label": "BRB", "icon": "scene", "kind": "scene", "scene": "BRB", "needsObs": true},
               {"id": "k8", "label": "Chatting", "icon": "scene", "kind": "scene", "scene": "Chatting", "needsObs": true},
               {"id": "k9", "label": "Ending", "icon": "scene", "kind": "scene", "scene": "Ending", "needsObs": true},
               {"id": "k10", "label": "Starting", "icon": "scene", "kind": "scene", "scene": "Starting", "needsObs": true},
               {"id": "k11", "label": "Seventh", "icon": "scene", "kind": "scene", "scene": "Seventh", "needsObs": true}
             ]}], "bar": []}
            """,
        ),
    )!!

    private val state = json(
        """{"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "muted", "micName": "Mic/Aux",
            "scenes": ["Gameplay", "BRB", "Chatting", "Ending", "Starting", "Seventh"]}""",
    )

    @Test
    fun theWatchGetsAFewKeysNeverFoldersNumbersOrHeldOnes() {
        // The Music bar shows too: the crown steps it (final design)
        assertEquals(listOf("k1", "k5", "k6", "k7", "k8", "k9"), watchKeys(deck).map { it.id })
        assertNull(watchKey(deck, "k3"), "ending the stream stays on the phone")
        assertNull(watchKey(deck, "k11"), "only the keys the watch shows")
        assertNull(watchKey(deck, "k10"), "the seventh plain key is past the watch's six")
        assertNull(watchKey(null, "k1"))
        assertEquals("Gameplay", watchKey(deck, "k1")?.label)
    }

    @Test
    fun keysPickedOnThePcForTheWatchComeFirstAndKeysKeptOffItNeverShow() {
        val picked = readDeck(
            json(
                """
                {"type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"], "panic": true,
                 "pages": [
                   {"id": "p1", "name": "Scenes", "keys": [
                     {"id": "k1", "label": "Gameplay", "icon": "gamepad", "kind": "scene", "scene": "Gameplay", "hideOn": ["watch"]},
                     {"id": "k2", "label": "BRB", "icon": "scene", "kind": "scene", "scene": "BRB"},
                     {"id": "k3", "label": "More", "icon": "folder", "kind": "group", "pages": [{"id": "p9", "name": "In", "keys": [
                       {"id": "k4", "label": "Mark", "icon": "flag", "kind": "chapter.add", "onWatch": true}
                     ]}]}
                   ]},
                   {"id": "p2", "name": "More", "keys": [
                     {"id": "k5", "label": "Save clip", "icon": "scissors", "kind": "replay.save", "onWatch": true},
                     {"id": "k6", "label": "Chat", "icon": "scene", "kind": "scene", "scene": "Chat", "onWatch": true, "hideOn": ["watch"]}
                   ]}
                 ], "bar": []}
                """,
            ),
        )!!
        // Picked: from a folder and a later page, in order; kept off the watch wins
        assertEquals(listOf("k4", "k5"), watchKeys(picked).map { it.id })
        assertNull(watchKey(picked, "k2"), "with keys picked, only those show")
        // Nothing picked: the first page's keys, without the one kept off the watch
        val none = picked.copy(
            pages = picked.pages.map { page ->
                page.copy(keys = page.keys.map { key ->
                    key.copy(onWatch = false, pages = key.pages.map { inner -> inner.copy(keys = inner.keys.map { it.copy(onWatch = false) }) })
                })
            },
        )
        assertEquals(listOf("k2"), watchKeys(none).map { it.id })
    }

    @Test
    fun theWatchsOwnOrderFromThePcPicksWhichShowAndWhere() {
        val ordered = deck.copy(watchOrder = listOf("k11", "k7", "k3"))
        // The PC's order first (a held key in it still never shows), then the rest as they were
        assertEquals(listOf("k11", "k7", "k1", "k5", "k6", "k8"), watchKeys(ordered).map { it.id })
        assertEquals("Seventh", watchKey(ordered, "k11")?.label, "a key moved into the first six shows")
        assertNull(watchKey(ordered, "k9"), "and the one moved out doesn't")
        val read = readDeck(json("""{"type":"deck","id":"d","profile":"P","profiles":["P"],"pages":[],"bar":[],"watchOrder":["a","b"]}"""))!!
        assertEquals(listOf("a", "b"), read.watchOrder)
    }

    @Test
    fun whatThePhoneSendsTheWatchReadsBack() {
        val sent = watchDeck(true, deck, state, mapOf("stream_dropped" to "Dropping frames"), "Saved")
        val read = readWatchDeck(sent.toString().encodeToByteArray())
        assertTrue(read.connected)
        assertTrue(read.live)
        assertEquals(true, read.micMuted)
        assertTrue(read.hasPanic)
        assertEquals(6, read.keys.size)
        assertEquals(Tone.Live, read.keys.first().tone, "Gameplay is on air")
        assertEquals("Saved", read.note)
        assertEquals("Dropping frames", read.warning)
        assertEquals("On air", watchStatus(read))
    }

    @Test
    fun withoutThePcTheWatchShowsNoKeys() {
        val read = readWatchDeck(watchDeck(false, deck, state, emptyMap(), null).toString().encodeToByteArray())
        assertFalse(read.connected)
        assertTrue(read.keys.isEmpty())
        assertEquals("Open the app on your phone", watchStatus(read))
    }

    @Test
    fun theWatchSpeaksThePhonesLanguage() {
        val sent = watchDeck(false, deck, state, emptyMap(), null, Language.Hindi)
        val read = readWatchDeck(sent.toString().encodeToByteArray())
        assertEquals(Language.Hindi, read.language)
        assertEquals("अपने फ़ोन पर ऐप खोलें", translate(watchStatus(read), read.language))
        assertEquals("पैनिक के लिए दबाए रखें", translate("Hold for Panic", Language.Hindi))
    }

    @Test
    fun anythingElseReadsAsWaiting() {
        assertEquals(WatchDeck.Waiting, readWatchDeck("not json".encodeToByteArray()))
        assertEquals(WatchDeck.Waiting, readWatchDeck(ByteArray(0)))
    }

    @Test
    fun theCrownStepsABarKeyByItsOwnStep() {
        val said = json(
            """{"type": "state", "obs": "connected", "keyWords": {"k5": {"level": 40, "muted": false}}}""",
        )
        val read = readWatchDeck(watchDeck(true, deck, said, emptyMap(), null).toString().encodeToByteArray())
        val music = read.keys.first { it.id == "k5" }
        assertTrue(music.bar)
        assertEquals(40, music.level)
        assertFalse(read.keys.first { it.id == "k1" }.bar)
        // One click up: the usual step of 5; down: 5 less
        assertEquals(WatchLevel("key:k5", volume = 45), watchLevel(deck, said, "k5|1"))
        assertEquals(WatchLevel("key:k5", volume = 35), watchLevel(deck, said, "k5|-1"))
        // Its own step from Edit deck, kept within 0 and 100
        val tens = deck.copy(pages = deck.pages.map { page ->
            page.copy(keys = page.keys.map { if (it.id == "k5") it.copy(bar = it.bar.copy(step = 10)) else it })
        })
        assertEquals(WatchLevel("key:k5", volume = 50), watchLevel(tens, said, "k5|1"))
        val high = json("""{"type": "state", "keyWords": {"k5": {"level": 98}}}""")
        assertEquals(WatchLevel("key:k5", volume = 100), watchLevel(tens, high, "k5|1"))
        // Not a bar, not on the watch, no level read, or no direction: nothing
        assertNull(watchLevel(deck, said, "k1|1"))
        assertNull(watchLevel(deck, said, "k11|1"))
        assertNull(watchLevel(deck, state, "k5|1"))
        assertNull(watchLevel(deck, said, "k5|0"))
        assertNull(watchLevel(deck, said, "k5"))
    }

    /** The phone's app closed: the watch says it's on its way, then why not, never only "Open the app". */
    @Test
    fun theWatchSaysItIsReachingThePc() {
        fun said(paired: Boolean, trying: Boolean) =
            watchStatus(readWatchDeck(watchDeck(false, null, null, emptyMap(), null, paired = paired, trying = trying).toString().encodeToByteArray()))
        assertEquals("Reaching your PC…", said(paired = true, trying = true))
        assertEquals("Can't reach your PC. Is it on?", said(paired = true, trying = false))
        assertEquals("Open the app on your phone", said(paired = false, trying = false))
        assertEquals("Reaching your PC…", watchStatus(WatchDeck.Waiting))
    }
}
