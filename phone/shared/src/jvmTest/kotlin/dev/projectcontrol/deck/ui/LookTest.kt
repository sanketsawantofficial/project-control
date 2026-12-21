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
        assertNotEquals(PhoneLook.text2, Midnight.text2)
        Midnight.follow(look("""{"accent":"red","contrast":"normal"}"""))
        assertEquals(MidnightBase.accent, Midnight.accent, "not a colour: Midnight's own")
        Midnight.follow(null)
        assertEquals(MidnightBase.link, Midnight.link)
        assertEquals(PhoneLook.text2, Midnight.text2, "back to the phone's own look, Midnight")
    }

    @Test
    fun aDarkLookBringsItsSurfacesAndAHalfSentSetIsIgnored() {
        val all = """"bg":"#071A22","surface1":"#0D2833","surface2":"#123440","surface3":"#18414F","line2":"#24505E","text":"#F0F7F9","text2":"#A9DDE6","text3":"#86BCC6""""
        Midnight.follow(look("""{"accent":"#CF2269","contrast":"normal","surfaces":{$all}}"""))
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#071A22")), Midnight.bg)
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#A9DDE6")), Midnight.text2)
        Midnight.follow(look("""{"contrast":"normal","surfaces":{"bg":"#071A22"}}"""))
        assertEquals(PhoneLook.bg, Midnight.bg)
        assertEquals(PhoneLook.surface2, Midnight.surface2)
        Midnight.follow(null)
        assertEquals(PhoneLook.bg, Midnight.bg)
    }

    @Test
    fun keysTakeThePcsStyleAndAnUnknownOneIsSoft() {
        Midnight.follow(look("""{"contrast":"normal","keyStyle":"outline"}"""))
        assertEquals("outline", Midnight.keyStyle)
        Midnight.follow(look("""{"contrast":"normal","keyStyle":"sparkly"}"""))
        assertEquals("soft", Midnight.keyStyle)
        Midnight.follow(look("""{"contrast":"normal","keyStyle":"solid"}"""))
        Midnight.follow(null)
        assertEquals("soft", Midnight.keyStyle, "the phone's own: soft")
    }

    @Test
    fun lightUsesTheLightSurfacesAndReadableWordsAndGoesBack() {
        val all = """"bg":"#071A22","surface1":"#0D2833","surface2":"#123440","surface3":"#18414F","line2":"#24505E","text":"#F0F7F9","text2":"#A9DDE6","text3":"#86BCC6""""
        Midnight.follow(look("""{"accent":"#F7931E","link":"#FFB870","contrast":"normal","surfaces":{$all}}"""))
        Midnight.useDay(true)
        assertEquals(PhoneDay.bg, Midnight.bg, "Light ignores a dark look's surfaces")
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#F7931E")), Midnight.accent, "the accent stays")
        for (words in listOf(Midnight.text, Midnight.text2, Midnight.text3, Midnight.liveText, Midnight.okText)) {
            assert(Midnight.contrast(words, Midnight.surface2) >= 4.5f) { "words read on Light" }
        }
        assert(Midnight.contrast(Midnight.link, Midnight.bg) >= 7f) { "links read 7 to 1 on Light" }
        assert(Midnight.contrast(keyColour("sand")!!, Midnight.surface2) >= 4.5f) { "key colours read on Light" }
        Midnight.useDay(false)
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#071A22")), Midnight.bg, "dark again: the PC's look comes back")
        Midnight.follow(null)
    }

    @Test
    fun thePhoneFollowsThePcsLookUnlessOneIsPickedOnThePhone() {
        // Following: the PC's look, turned light or dark by the phone's own Light or dark
        assertEquals("mono", lookNow(FOLLOW_PC, "mono", day = false))
        assertEquals("daylight", lookNow(FOLLOW_PC, "mono", day = true))
        assertEquals("studio", lookNow(FOLLOW_PC, "studio", day = true))
        assertEquals("midnight", lookNow(FOLLOW_PC, "studio", day = false))
        assertEquals("midnight", lookNow(FOLLOW_PC, null, day = false), "a PC that shares none: Midnight")
        assertEquals("midnight", lookNow(FOLLOW_PC, "neon", day = false))
        // Picked on the phone: that look, whatever the PC and the time of day
        assertEquals("studio", lookNow("studio", "mono", day = false))
        assertEquals("mono", lookNow("mono", "daylight", day = true))
    }

    @Test
    fun studioPickedOnThePhoneIsWarmGreyWithEmberAndReadableWords() {
        Midnight.follow(look("""{"id":"midnight","accent":"#F7931E","link":"#FFB870","contrast":"normal"}"""))
        Midnight.useLook("studio", light = false)
        assertEquals("studio", Midnight.look)
        assertEquals(true, Midnight.day, "Studio is drawn light")
        assertEquals(PhoneStudio.all[0], Midnight.bg)
        assertEquals(PhoneStudio.accent, Midnight.accent, "its own orange, Ember")
        for (words in listOf(Midnight.text, Midnight.text2, Midnight.text3, Midnight.liveText, Midnight.okText, Midnight.warnText)) {
            assert(Midnight.contrast(words, Midnight.surface2) >= 4.5f) { "words read on Studio's keys" }
            assert(Midnight.contrast(words, Midnight.surface1) >= 4.5f) { "words read on Studio's cards" }
        }
        assert(Midnight.contrast(Midnight.link, Midnight.bg) >= 7f) { "links read 7 to 1 on Studio" }
        Midnight.useLook(FOLLOW_PC, light = false)
        assertEquals("midnight", Midnight.look)
        assertEquals(Midnight.colour(kotlinx.serialization.json.JsonPrimitive("#F7931E")), Midnight.accent, "back to the PC's accent")
        Midnight.follow(null)
    }

    @Test
    fun monoIsBlackAndWhiteWithOutlinedKeysPickedOrFollowed() {
        Midnight.follow(null)
        Midnight.useLook("mono", light = true)
        assertEquals("mono", Midnight.look)
        assertEquals("outline", Midnight.keyStyle)
        assertEquals(PhoneMono.all[0], Midnight.bg)
        assertEquals(PhoneMono.accent, Midnight.accent)
        assert(Midnight.contrast(Midnight.text2, Midnight.surface2) >= 7f) { "Mono's words are near white" }
        // Followed from the PC: its outlines and surfaces come with it
        Midnight.useLook(FOLLOW_PC, light = false)
        Midnight.follow(look("""{"id":"mono","accent":"#FFFFFF","link":"#FFFFFF","contrast":"normal","keyStyle":"outline"}"""))
        assertEquals("mono", Midnight.look)
        assertEquals("outline", Midnight.keyStyle)
        Midnight.follow(null)
        assertEquals("midnight", Midnight.look)
        assertEquals("soft", Midnight.keyStyle)
    }
}
