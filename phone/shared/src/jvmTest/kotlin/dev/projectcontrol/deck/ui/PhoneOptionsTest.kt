package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class PhoneOptionsTest {
    @Test
    fun theScreenStaysOnAsChosen() {
        assertTrue(keepAwake(ScreenOn.Connected, connected = true, live = false))
        assertFalse(keepAwake(ScreenOn.Connected, connected = false, live = false))
        assertFalse(keepAwake(ScreenOn.Live, connected = true, live = false))
        assertTrue(keepAwake(ScreenOn.Live, connected = true, live = true))
        assertFalse(keepAwake(ScreenOn.Live, connected = false, live = true), "no link: the phone can't know it's live")
        assertFalse(keepAwake(ScreenOn.Phone, connected = true, live = true))
    }

    @Test
    fun dimOnlyAfterAMinuteOnTheDeckWithNoWarning() {
        assertFalse(dimNow(on = false, idleMs = 120_000, onTheDeck = true, warning = false))
        assertFalse(dimNow(on = true, idleMs = 59_000, onTheDeck = true, warning = false))
        assertTrue(dimNow(on = true, idleMs = 60_000, onTheDeck = true, warning = false))
        assertFalse(dimNow(on = true, idleMs = 120_000, onTheDeck = true, warning = true), "Mic Guard's warning is never dimmed")
        assertFalse(dimNow(on = true, idleMs = 120_000, onTheDeck = false, warning = false), "a tally light stays bright")
    }

    @Test
    fun theBatteryWarnsOnlyWhileLiveLowAndNotCharging() {
        assertEquals("Phone battery 15%: plug it in", batteryWords(15, charging = false, live = true))
        assertEquals("Phone battery 20%: plug it in", batteryWords(20, charging = false, live = true))
        assertNull(batteryWords(21, charging = false, live = true))
        assertNull(batteryWords(15, charging = true, live = true))
        assertNull(batteryWords(15, charging = false, live = false))
        assertNull(batteryWords(null, charging = false, live = true))
    }

    @Test
    fun optionsComeBackAsSaved() {
        val all = PhoneOptions(buzz = true, upright = true, hideBars = true, screenOn = ScreenOn.Live, dim = true, keyWords = true, barFace = Face.Words, panicFace = Face.Icon, theme = Theme.Light)
        assertEquals(all, decodeOptions(encodeOptions(all)))
        assertEquals(PhoneOptions(), decodeOptions(encodeOptions(PhoneOptions())))
        assertEquals(PhoneOptions(), decodeOptions(null), "nothing saved: the first choices")
        assertEquals(PhoneOptions(), decodeOptions("screen=Sometimes,unknown"), "anything unknown is ignored")
        val studio = PhoneOptions(look = "studio")
        assertEquals(studio, decodeOptions(encodeOptions(studio)), "a look picked on the phone stays")
        assertEquals(FOLLOW_PC, decodeOptions("look=sparkly").look, "an unknown look follows the PC")
    }

    @Test
    fun aPhoneWithTheOldWordsSwitchOnKeepsItsWords() {
        val old = decodeOptions("barWords,screen=Live")
        assertTrue(old.keyWords)
        assertEquals(Face.Both, old.barFace)
        assertEquals(old, decodeOptions(encodeOptions(old)))
        assertEquals(Face.Icon, decodeOptions("screen=Live").barFace)
        assertEquals(Face.Both, decodeOptions("panic=Sparkly").panicFace, "an unknown choice is the first one")
    }

    @Test
    fun systemFollowsThePhoneAndLightOrDarkStay() {
        assertEquals(Theme.System, PhoneOptions().theme)
        assertTrue(dayNow(Theme.System, phoneIsDark = false))
        assertTrue(!dayNow(Theme.System, phoneIsDark = true))
        assertTrue(dayNow(Theme.Light, phoneIsDark = true))
        assertTrue(!dayNow(Theme.Dark, phoneIsDark = false))
    }

    @Test
    fun theDeckIsFullScreenUnlessTurnedOff() {
        assertTrue(PhoneOptions().hideBars)
        assertTrue(decodeOptions("buzz,screen=Live").hideBars, "phones that saved before keep the new default")
        val off = PhoneOptions(hideBars = false)
        assertEquals(off, decodeOptions(encodeOptions(off)))
    }

    @Test
    fun aNameIsTrimmedAndNeverEmpty() {
        assertEquals("Desk phone", phoneNameToSend("  Desk phone "))
        assertNull(phoneNameToSend("   "))
    }

    @Test
    fun effectsSwitchesAreKeptAndNotesWaitWhileLive() {
        val off = PhoneOptions(holdPopups = true, scenePictures = false, liveLevels = false)
        assertEquals(off, decodeOptions(encodeOptions(off)))
        val first = decodeOptions(null)
        assertEquals(false, first.holdPopups)
        assertEquals(true, first.scenePictures, "pictures and levels are on at first")
        assertEquals(true, first.liveLevels)
        assertEquals(null, noteToShow("Clip saved", null, live = true, hold = true))
        assertEquals("Clip saved", noteToShow("Clip saved", null, live = true, hold = false))
        assertEquals("While live: Clip saved", noteToShow(null, "Clip saved", live = false, hold = true))
        assertEquals("Scene: Gaming", noteToShow("Scene: Gaming", "Clip saved", live = false, hold = true))
    }
}
