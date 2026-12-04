package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class TabletTest {
    @Test
    fun aSmallTabletGetsFiveColumnsAndABigOneSix() {
        assertNull(tabletColumns(599, KeySize.Large))
        assertEquals(5, tabletColumns(600, KeySize.Large))
        assertEquals(5, tabletColumns(899, KeySize.Medium))
        assertEquals(6, tabletColumns(900, KeySize.Medium))
    }

    @Test
    fun smallAndListKeepTheirOwnColumns() {
        assertNull(tabletColumns(1200, KeySize.Small))
        assertNull(tabletColumns(1200, KeySize.List))
    }

    @Test
    fun onlyABigTabletHasThePanelBeside() {
        assertFalse(hasSidePanel(899))
        assertTrue(hasSidePanel(900))
    }

    @Test
    fun sixKeysStillFitBesideThePanel() {
        val keys = 1024 - 2 * 12 - SIDE_PANEL_WIDTH - 10 // margins, the panel, the gap
        assertTrue(columnsFor(keys, KeySize.Medium) >= 6)
    }
}
