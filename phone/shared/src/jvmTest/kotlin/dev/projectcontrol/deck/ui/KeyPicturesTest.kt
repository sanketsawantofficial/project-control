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
}
