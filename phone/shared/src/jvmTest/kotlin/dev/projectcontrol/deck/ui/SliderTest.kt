package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject

class SliderTest {
    private val key = Key("k1", "Music", "", SLIDER_KIND, needsObs = true, hold = false, source = "Desktop Audio")
    private fun state(text: String) = Json.parseToJsonElement(text).jsonObject

    @Test
    fun aSliderKeyReadsItsVolumeOnlyAsThePcSaidIt() {
        // OBS hasn't said: no slider, the press answers why
        assertNull(sliderLevel(key, state("""{"obs":"closed"}""")))
        val level = sliderLevel(key, state("""{"keyWords":{"k1":{"text":"Muted","tone":"over","level":40,"muted":true}}}"""))
        // Its "which" names the key, so the PC sets only that key's own sound
        assertEquals(LevelView("key:k1", "Desktop Audio", true, 40), level)
    }

    @Test
    fun windowsAndAProgramsVolumeAreSlidersToo() {
        // Plan 9.13: the PC's own volume and one program's open the same slider
        val pc = Key("k2", "PC", "", "pc.volume.slider", needsObs = false, hold = false)
        val app = Key("k3", "Music", "", "app.volume.slider", needsObs = false, hold = false)
        assert(pc.kind in SLIDER_KINDS && app.kind in SLIDER_KINDS)
        assertEquals(LevelView("key:k2", "PC", false, 60), sliderLevel(pc, state("""{"keyWords":{"k2":{"text":"60%","level":60,"muted":false}}}""")))
        // A program that plays nothing has no slider; its sheet says so, not "OBS is closed"
        assertNull(sliderLevel(app, state("""{"keyWords":{"k3":{"text":"Not playing"}}}""")))
        assertEquals("Not playing", sliderWaiting(app))
        assertEquals("OBS is closed", sliderWaiting(key))
    }

    @Test
    fun aLightsLevelAndWarmthAreBarsToo() {
        // What a bar key can control (final design): a lamp's level and its warmth
        val lamp = Key("k4", "Desk lamp", "", "hue.level", needsObs = false, hold = false)
        val warmth = Key("k5", "Warmth", "", "elgato.warmth", needsObs = false, hold = false)
        assert(lamp.kind in SLIDER_KINDS && warmth.kind in SLIDER_KINDS)
        // It reads in the light's own words, and its button turns the lamp on, never "Mute"
        assertEquals(LevelView("key:k4", "Desk lamp", true, 30, "Off", LevelSwitch.Light), sliderLevel(lamp, state("""{"keyWords":{"k4":{"text":"Off","tone":"over","level":30,"muted":true}}}""")))
        assertNull(sliderLevel(warmth, state("""{"keyWords":{"k5":{"text":"No answer"}}}""")))
        assertEquals("No answer", sliderWaiting(warmth))
        assert(isWarmth(warmth.kind) && !isWarmth(lamp.kind))
        assertEquals(Midnight.warmLight, warmthColour(0f), "warm at the bottom")
        assertEquals(Midnight.coolLight, warmthColour(1f), "cool at the top")
    }

    @Test
    fun theTransitionsLengthIsABarWithNoMute() {
        // What a bar key can control (final design): how long OBS's scene transition lasts
        val bar = Key("k6", "Fade", "", TRANSITION_KIND, needsObs = true, hold = false)
        assert(bar.kind in SLIDER_KINDS)
        assertEquals(
            LevelView("key:k6", "Fade", false, 13, "310 ms", LevelSwitch.None),
            sliderLevel(bar, state("""{"keyWords":{"k6":{"text":"310 ms","level":13,"muted":false}}}""")),
        )
        assertNull(sliderLevel(bar, state("""{"keyWords":{"k6":{"text":"OBS is closed"}}}""")))
        assertEquals("OBS is closed", sliderWaiting(bar))
    }

    @Test
    fun anUpAndDownBarShowsADashAndStepsWithItsButtons() {
        // Final design: "a value the app can't report shows a dash and works as − and +"
        val bar = Key("k7", "Zoom", "", STEPS_KIND, needsObs = false, hold = false)
        assert(bar.kind in SLIDER_KINDS)
        assertEquals(
            LevelView("key:k7", "Zoom", false, 50, "—", LevelSwitch.Steps),
            sliderLevel(bar, state("""{"keyWords":{"k7":{"text":"—","level":50,"muted":false}}}""")),
        )
        // − and + send one step each, never a level
        assertEquals(
            mapOf("key" to "k7", "step" to "1"),
            dev.projectcontrol.deck.link.ToPc.Level("key:k7", step = 1).fields().mapValues { it.value.toString().trim('"') },
        )
    }
}
