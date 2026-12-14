package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class KeyPicturesTest {
    @Test
    fun onlyThePcsOwnPictureIdsAreTaken() {
        assertTrue(KeyPictures.isId("0123456789abcdef"))
        assertFalse(KeyPictures.isId("../../secret.png"))
        assertFalse(KeyPictures.isId("0123456789ABCDEF"))
        assertNull(KeyPictures.png("../x", "AAAA"))
        assertContentEquals(byteArrayOf(1, 2, 3), KeyPictures.png("0123456789abcdef", "AQID"))
        assertNull(KeyPictures.png("0123456789abcdef", "not base64!"))
    }

    @Test
    fun aKeyShowsItsUsualIconUntilThePictureArrives() {
        assertNull(KeyPictures.of("picture:0123456789abcdef"))
        assertNull(KeyPictures.of("mic"))
        assertEquals(ICONS.getValue("app"), iconPath("picture:0123456789abcdef"))
    }

    @Test
    fun aGifPlaysItsFramesInTurnAndAnythingOddStandsStill() {
        // Three frames of 100 ms in a strip 144 high: 48 each
        assertTrue(KeyPicture.moves(height = 144, frames = 3, ms = 100))
        assertEquals(listOf(0, 0, 1, 2, 0), listOf(0L, 99L, 100L, 250L, 300L).map { KeyPicture.frameAt(it, 3, 100) })
        // A strip that doesn't split evenly, too many frames, or a silly time: still
        assertFalse(KeyPicture.moves(height = 144, frames = 5, ms = 100))
        assertFalse(KeyPicture.moves(height = 4800, frames = 100, ms = 100))
        assertFalse(KeyPicture.moves(height = 144, frames = 3, ms = 5))
        assertFalse(KeyPicture.moves(height = 144, frames = 1, ms = 100))
        assertEquals(0, KeyPicture.frameAt(500, 1, 0))
    }
}
