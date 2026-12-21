package dev.projectcontrol.deck.phone

import dev.projectcontrol.deck.link.ToPc
import java.io.File
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlin.test.Test
import kotlin.test.assertEquals

/** Each message to the PC has its own type (plan 5.23), checked against tests/vectors. */
class ToPcTest {
    private val vectors = Json.parseToJsonElement(File("../../tests/vectors/messages.json").readText())
        .jsonObject.getValue("toPc").jsonArray.map { it.jsonObject }

    private val plan = vectors.first { it["type"] == JsonPrimitive("plan") }.getValue("parts")

    /** One of each, as in the vectors. */
    private val samples: List<ToPc> = listOf(
        ToPc.Press("main", "k1", slot = "long_press"),
        ToPc.Sound("airhorn"),
        ToPc.SoundStop,
        ToPc.SoundTest(true),
        ToPc.RenameMe("Desk phone"),
        ToPc.ForgetMe,
        ToPc.Quick("clip"),
        ToPc.Profile("Gaming"),
        ToPc.Level("mic", volume = 70),
        ToPc.Mic,
        ToPc.Fix("safe"),
        ToPc.MicTest,
        ToPc.GoLive(false),
        ToPc.MicGuard("meant_it"),
        ToPc.Panic("mic"),
        ToPc.BringBack(2),
        ToPc.PanicAgain(listOf(1, 3)),
        ToPc.Undo,
        ToPc.Mark,
        ToPc.Picture("program"),
        ToPc.Numbers,
        ToPc.DeskSign("Focus"),
        ToPc.Plan(plan),
        ToPc.PlanStart,
        ToPc.PlanNext,
        ToPc.PlanStop,
        ToPc.Transition("Fade"),
        ToPc.Break,
        ToPc.Scene("Be right back"),
        ToPc.PreviewFirst(true),
        ToPc.PreviewScene("Camera"),
        ToPc.OnAir,
        ToPc.Health(mapOf("battery" to JsonPrimitive(80)), "Auto", false),
        ToPc.Chat(
            listOf(
                mapOf(
                    "name" to JsonPrimitive("viewer"),
                    "text" to JsonPrimitive("hi"),
                    "color" to JsonPrimitive("#9147FF"),
                    "platform" to JsonPrimitive("twitch"),
                    "paid" to JsonPrimitive(false),
                ),
            ),
            mapOf("kick" to "Kick chat stopped"),
        ),
        ToPc.Pong(JsonPrimitive(1700000000000L)),
        ToPc.Giveaway("draw"),
        ToPc.Timer("k1", 30),
        ToPc.Mode("streaming"),
        ToPc.CallBoth,
        ToPc.Present("next"),
    )

    /** A new type of message must get a sample here, or this doesn't build. */
    @Suppress("unused")
    private fun covered(message: ToPc): Unit = when (message) {
        is ToPc.Press, is ToPc.Sound, ToPc.SoundStop, is ToPc.SoundTest, is ToPc.RenameMe, ToPc.ForgetMe,
        is ToPc.Quick, is ToPc.Profile, is ToPc.Level, ToPc.Mic, is ToPc.Fix, ToPc.MicTest, is ToPc.GoLive, is ToPc.MicGuard,
        is ToPc.Panic, is ToPc.BringBack, is ToPc.PanicAgain, ToPc.Undo, ToPc.Mark, is ToPc.Picture, ToPc.Numbers,
        is ToPc.DeskSign, is ToPc.Plan, ToPc.PlanStart, ToPc.PlanNext, ToPc.PlanStop, is ToPc.Transition,
        ToPc.Break, is ToPc.Scene, is ToPc.PreviewFirst, is ToPc.PreviewScene, ToPc.OnAir, is ToPc.Health,
        is ToPc.Chat, is ToPc.Pong, is ToPc.Giveaway, is ToPc.Mode, is ToPc.Timer, ToPc.CallBoth, is ToPc.Present -> Unit
    }

    @Test
    fun eachMessageIsAsTheVectorsSay() {
        assertEquals(vectors.size, samples.size, "one sample for each message in the vectors")
        for ((sample, vector) in samples.zip(vectors)) assertEquals(vector, sample.json(), sample.type)
    }

    @Test
    fun eachTypeIsTheVectorsOwn() {
        assertEquals(vectors.map { (it["type"] as JsonPrimitive).content }, samples.map { it.type })
    }

    @Test
    fun optionalFieldsAreLeftOutAndSliderKeysNameTheirKey() {
        assertEquals(JsonObject(mapOf("type" to JsonPrimitive("panic"))), ToPc.Panic().json())
        assertEquals(
            JsonObject(mapOf("type" to JsonPrimitive("level"), "key" to JsonPrimitive("k9"), "mute" to JsonPrimitive(true))),
            ToPc.Level("key:k9", mute = true).json(),
        )
        // Push to talk wins over the slot
        assertEquals(JsonPrimitive("down"), ToPc.Press("d", "k", slot = "ptt_down", ptt = "down").json()["ptt"])
        assertEquals(null, ToPc.Press("d", "k", slot = "ptt_down", ptt = "down").json()["slot"])
        assertEquals(JsonArray(listOf(JsonPrimitive(1))), ToPc.PanicAgain(listOf(1)).json()["items"])
    }
}
