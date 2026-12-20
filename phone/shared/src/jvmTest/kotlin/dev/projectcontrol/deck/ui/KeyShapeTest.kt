package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals

/** Look and feel (final design): the PC's key shape and spacing reach a phone that follows it. */
class KeyShapeTest {
    @AfterTest
    fun putBack() = Midnight.follow(null)

    @Test
    fun shapesAndSpacingsReadAsThePcSendsThem() {
        assertEquals(1f, keyRoundFor(null))
        assertEquals(1f, keyRoundFor("rounded"))
        assertEquals(0.35f, keyRoundFor("square"))
        assertEquals(1.8f, keyRoundFor("round"))
        assertEquals(KEY_GAP, keyGapFor(null))
        assertEquals(6, keyGapFor("compact"))
        assertEquals(14, keyGapFor("roomy"))
    }

    @Test
    fun aPhoneFollowingThePcTakesItsShapeAndSpacing() {
        val look = Json.parseToJsonElement("""{"id": "midnight", "accent": "#F7931E", "link": "#F7931E", "keyShape": "square", "spacing": "compact"}""") as JsonObject
        Midnight.follow(look)
        assertEquals(0.35f, Midnight.keyRound)
        assertEquals(6, Midnight.keyGap)
        Midnight.follow(null)
        assertEquals(1f, Midnight.keyRound, "the phone's own look: the design's corners")
        assertEquals(KEY_GAP, Midnight.keyGap)
    }
}
