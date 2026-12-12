package dev.projectcontrol.deck.ui

import dev.projectcontrol.deck.model.Key
import kotlin.test.Test
import kotlin.test.assertEquals

/** Plan 5.19: a long press says what a key does, in plain words. */
class KeyAboutTest {
    private fun key(kind: String, steps: Int = 0, scene: String? = null, source: String? = null) =
        Key("k", "Game", "", kind, needsObs = true, hold = false, scene = scene, source = source, steps = steps)

    @Test
    fun aKeySaysWhatItDoes() {
        assertEquals("Switches to Gameplay", keyAbout(key("scene", scene = "Gameplay")))
        assertEquals("Runs 3 steps, one after another", keyAbout(key("steps", steps = 3)))
        assertEquals("Runs 1 step", keyAbout(key("steps", steps = 1)))
        assertEquals("Mutes or unmutes Mic", keyAbout(key("mute.toggle", source = "Mic")))
        assertEquals("Game (in OBS)", keyAbout(key("record.toggle")))
    }

    @Test
    fun aLabelOfDashesIsADivider() {
        kotlin.test.assertTrue(isDividerLabel("------"))
        kotlin.test.assertTrue(isDividerLabel(" — — "))
        kotlin.test.assertFalse(isDividerLabel("-"))
        kotlin.test.assertFalse(isDividerLabel("Go - live"))
        kotlin.test.assertFalse(isDividerLabel(""))
    }
}
