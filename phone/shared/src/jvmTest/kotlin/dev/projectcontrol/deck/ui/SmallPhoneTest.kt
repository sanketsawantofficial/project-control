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
    fun anUprightPhoneShowsThreeKeysAcrossAtLargeAndMedium() {
        val inside = 360 - 2 * 16
        assertEquals(3, phoneColumns(inside, KeySize.Large))
        assertEquals(3, phoneColumns(inside, KeySize.Medium))
        // Small and List keep their own; tablets have theirs
        assertEquals(null, phoneColumns(inside, KeySize.Small))
        assertEquals(null, phoneColumns(700, KeySize.Large))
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

class FillTheHeightTest {
    @Test
    fun keysShareTheHeightButNeverDropUnderTheirMinimum() {
        // Nine keys, three rows, 330 dp: each row gets (330 - 20) / 3 = 103, square at 102 wide
        assertEquals(100, fillHeight(320, 3, 96, 102))
        assertEquals(102, fillHeight(500, 3, 96, 102))
        // A full page that doesn't fit keeps the minimum and scrolls
        assertEquals(96, fillHeight(300, 6, 96, 102))
    }

    @Test
    fun keysStaySquareNeverTallBars() {
        assertEquals(102, fillHeight(500, 1, 96, 102))
        assertEquals(96, fillHeight(500, 0, 96, 102))
    }
}

class SwipePagesTest {
    @Test
    fun aSwipeOf48DpOrMoreTurnsOnePageNeverPastTheEnds() {
        assertEquals(1, turnPage(0, 3, -60f))
        assertEquals(0, turnPage(1, 3, 60f))
        assertEquals(2, turnPage(2, 3, -200f))
        assertEquals(0, turnPage(0, 3, 200f))
        assertEquals(1, turnPage(1, 3, -20f))
    }
}
