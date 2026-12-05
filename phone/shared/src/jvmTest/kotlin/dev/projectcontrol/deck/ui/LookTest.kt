package dev.projectcontrol.deck.ui

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals

class LookTest {
    private fun look(text: String) = Json.parseToJsonElement(text) as JsonObject

    @Test
    fun thePhoneTakesThePcsAccentAndContrastAndGoesBackWithout() {
        Midnight.follow(look("""{"accent":"#2F62E0","link":"#9DB8FF","contrast":"high"}"""))
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#2F62E0")), Midnight.accent)
        assertNotEquals(MidnightBase.text2, Midnight.text2)
        Midnight.follow(look("""{"accent":"red","contrast":"normal"}"""))
        assertEquals(MidnightBase.accent, Midnight.accent, "not a colour: Midnight's own")
        Midnight.follow(null)
        assertEquals(MidnightBase.link, Midnight.link)
        assertEquals(MidnightBase.text2, Midnight.text2)
    }
}
