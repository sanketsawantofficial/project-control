package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** Plan 6.94: What's new shows once after an update, never on a first start. */
class UpdatedTest {
    @Test
    fun onlyAnUpdateShowsWhatsNew() {
        assertNull(updatedFrom(null, "0.74.0"), "a first start has nothing to compare")
        assertNull(updatedFrom("0.74.0", "0.74.0"), "the same version: already seen")
        assertEquals("0.73.0", updatedFrom("0.73.0", "0.74.0"))
        assertEquals("", updatedFrom(null, "0.74.0", paired = true), "paired before versions were kept: an update")
        assertNull(updatedFrom("0.74.0", "0.74.0", paired = true))
    }
}
