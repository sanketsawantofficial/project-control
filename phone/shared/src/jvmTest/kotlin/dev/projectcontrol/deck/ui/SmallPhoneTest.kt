package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class SmallPhoneTest {
    @Test
    fun a360dpPhoneGetsThreeMediumKeysAcross() {
        val inside = 360 - 2 * 12 // the deck's margins
        assertEquals(2, columnsFor(inside, KeySize.Large))
        assertEquals(3, columnsFor(inside, KeySize.Medium))
        assertEquals(4, columnsFor(inside, KeySize.Small))
        assertEquals(1, columnsFor(inside, KeySize.List))
    }

    @Test
    fun keysAreNeverTooShort() {
        assertTrue(KeySize.Large.height >= 96 && KeySize.Medium.height >= 96)
        assertTrue(KeySize.Small.height >= 56 && KeySize.List.height >= 56)
    }
}

class ThreeAcrossTest {
    @Test
    fun anUprightPhoneShowsTwoKeysAcrossAtLargeAndThreeAtMedium() {
        val inside = 360 - 2 * 16
        assertEquals(2, phoneColumns(inside, KeySize.Large))
        assertEquals(3, phoneColumns(inside, KeySize.Medium))
        // Small and List keep their own; tablets have theirs
        assertEquals(4, phoneColumns(inside, KeySize.Small))
        assertEquals(null, phoneColumns(700, KeySize.Large))
    }

    /** Hand test, 23 Dec: Large looked just like Medium. */
    @Test
    fun everyKeySizeLooksDifferentUprightAndOnItsSide() {
        for (inside in listOf(328, 360, 380)) {
            val across = listOf(KeySize.Large, KeySize.Medium, KeySize.Small).map { phoneColumns(inside, it)!! }
            assertEquals(across.sorted().distinct(), across, "upright, $inside wide: $across")
        }
        for (inside in listOf(560, 640, 720, 800)) {
            val across = listOf(KeySize.Large, KeySize.Medium, KeySize.Small).map { sideColumns(inside, it) }
            assertEquals(across.sorted().distinct(), across, "on its side, $inside wide: $across")
            for (each in across) assertTrue(sideKey(inside, each) >= 56)
        }
        for (wide in listOf(600, 800, 1000, 1280)) assertTrue(tabletColumns(wide, KeySize.Large)!! < tabletColumns(wide, KeySize.Medium)!!)
    }

    @Test
    fun twoAcrossOnlyWhenThreeWouldBeNarrowerThan96() {
        // A 320 dp phone: three would be 89 dp wide
        assertEquals(2, phoneColumns(320 - 32, KeySize.Large))
        // 308 is the narrowest that fits three 96 dp keys and two gaps
        assertEquals(3, phoneColumns(308, KeySize.Medium))
        assertEquals(2, phoneColumns(307, KeySize.Medium))
    }

    @Test
    fun aKeyIsShownAsItsIconAloneOnlyWhenThePcSaysSo() {
        val deck = dev.projectcontrol.deck.model.readDeck(
            kotlinx.serialization.json.Json.parseToJsonElement(
                """{"type":"deck","id":"d","pages":[{"id":"p","name":"Main","keys":[
                {"id":"a","label":"Start stream","icon":"stream","kind":"stream.start","iconOnly":true},
                {"id":"b","label":"Gameplay","icon":"scene","kind":"scene","scene":"Gameplay"}]}]}""",
            ) as kotlinx.serialization.json.JsonObject,
        )!!
        val keys = deck.pages.first().keys
        assertTrue(keys[0].iconOnly)
        assertEquals(false, keys[1].iconOnly)
        // Shift puts a named key in its place: the name shows
        assertEquals(false, dev.projectcontrol.deck.model.shifted(keys[0].copy(shift = "Clip")).iconOnly)
    }
}

class SixAcrossOnItsSideTest {
    @Test
    fun onItsSideSixSquareKeysShareTheWidth() {
        // 650 dp for the keys: (650 - 5 x 10) / 6 = 100 dp squares
        assertEquals(100, sideKey(650))
        // Never under 56 dp
        assertEquals(56, sideKey(300))
    }
}

class SwipePagesTest {
    @Test
    fun aSwipeOf48DpOrMoreTurnsOnePageNeverPastTheEnds() {
        assertEquals(1, turnPage(0, 3, -60f))
        assertEquals(0, turnPage(1, 3, 60f))
        // The pages loop: past the last is the first, back from the first is the last
        assertEquals(0, turnPage(2, 3, -200f))
        assertEquals(2, turnPage(0, 3, 200f))
        assertEquals(0, turnPage(0, 1, -200f))
        // With many pages the dots move with you, this page in the middle
        assertEquals(listOf(0, 1, 2), dotWindow(1, 3))
        assertEquals(listOf(7, 8, 9, 0, 1, 2, 3), dotWindow(0, 10))
        assertEquals(listOf(6, 7, 8, 9, 0, 1, 2), dotWindow(9, 10))
        assertEquals(1, turnPage(1, 3, -20f))
    }
}
