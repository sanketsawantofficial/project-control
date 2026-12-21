package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class EffectsTest {
    @Test
    fun autoPicksLightOnAWeakPhone() {
        assertTrue(effectsOn(Effects.Auto, weakPhone = false, reducedMotion = false))
        assertFalse(effectsOn(Effects.Auto, weakPhone = true, reducedMotion = false))
        assertTrue(effectsOn(Effects.Full, weakPhone = true, reducedMotion = false))
        assertFalse(effectsOn(Effects.Light, weakPhone = false, reducedMotion = false))
    }

    @Test
    fun reducedMotionAlwaysWins() {
        for (choice in Effects.entries) assertFalse(effectsOn(choice, weakPhone = false, reducedMotion = true))
    }

    @Test
    fun aLowBatteryNotChargingMeansSaverUntilItCharges() {
        assertTrue(lowBattery(19, charging = false))
        assertFalse(lowBattery(19, charging = true), "charging")
        assertFalse(lowBattery(20, charging = false))
        assertFalse(lowBattery(null, charging = false), "Android won't say")
        for (choice in Effects.entries) assertFalse(effectsOn(choice, weakPhone = false, reducedMotion = false, lowBattery = true))
    }
}
