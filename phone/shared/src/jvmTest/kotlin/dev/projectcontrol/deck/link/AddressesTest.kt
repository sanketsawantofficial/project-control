package dev.projectcontrol.deck.link

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class AddressesTest {
    @Test
    fun `a new address goes first and the list stays short`() {
        assertEquals(listOf("10.0.0.9", "10.0.0.8"), addressesNow(listOf("10.0.0.9"), listOf("10.0.0.8")))
        // Back at an old address: moved to the front, not listed twice
        assertEquals(listOf("10.0.0.8", "10.0.0.9"), addressesNow(listOf("10.0.0.8"), listOf("10.0.0.9", "10.0.0.8")))
        // What beta.11 could save, and then crash on at every start
        assertEquals(listOf("10.0.0.9", "10.0.0.8"), addressesNow(listOf("10.0.0.9"), listOf("fe80::7e1e:52ff:feb9:b0f6%wlan0", "10.0.0.8")))
        var known = listOf("10.0.0.1")
        for (last in 2..60) known = addressesNow(listOf("10.0.0.$last"), known)
        assertEquals(listOf("10.0.0.60", "10.0.0.59", "10.0.0.58", "10.0.0.57"), known)
    }

    @Test
    fun `a PC on a cable and on Wi-Fi keeps both, the one that answered first`() {
        val both = listOf("10.0.0.254", "10.0.0.1")
        assertEquals(both + "10.0.0.7", addressesNow(both, listOf("10.0.0.7", "10.0.0.1")))
        assertEquals(listOf("10.0.0.1", "10.0.0.254", "10.0.0.7"), addressesNow(listOf("10.0.0.1"), both + "10.0.0.7"))
        // Nothing answered yet: the list as it was
        assertEquals(both, addressesNow(emptyList(), both))
    }

    @Test
    fun `only an IPv4 address counts`() {
        assertEquals("192.168.1.20", homeAddress("192.168.1.20"))
        for (odd in listOf(null, "", "fe80::1%wlan0", "::ffff:10.0.0.1", "my-pc.local", "1.2.3", "1.2.3.999")) assertNull(homeAddress(odd), odd)
    }
}
