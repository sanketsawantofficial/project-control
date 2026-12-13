package dev.projectcontrol.deck.shots

import dev.projectcontrol.deck.ui.ICONS
import java.io.File
import kotlin.test.Test
import kotlin.test.assertTrue

/**
 * Plan 8.19: every icon the phone's pictures name is one the phone has. A name it doesn't
 * know draws the plain app icon, and the pictures then look worse than the app.
 */
class ShotIconsTest {
    @Test
    fun everyPictureIconIsARealOne() {
        val source = File("src/jvmTest/kotlin/dev/projectcontrol/deck/shots/PhoneShots.kt").readText()
        val inLists = Regex("""listOf\("[^"]*", "([A-Za-z]+)", "[a-z._]+", "[a-z]*"\)""").findAll(source).map { it.groupValues[1] }
        val inJson = Regex(""""icon": "([A-Za-z]+)"""").findAll(source).map { it.groupValues[1] }
        val named = (inLists + inJson).toSet()
        assertTrue(named.size > 20, "found the pictures' icons: $named")
        val missing = named - ICONS.keys
        assertTrue(missing.isEmpty(), "the phone has no icon called $missing")
    }

    @Test
    fun theBigTextPictureUsesAndroidsTextSize() {
        val source = File("src/jvmTest/kotlin/dev/projectcontrol/deck/shots/PhoneShots.kt").readText()
        val shot = source.substringAfter("shoot(\"small-big-text\"").substringBefore("\n        }")
        assertTrue("AtTextSize(200)" in shot && "textSize = 200" in shot, "the big-text picture sets 200% as EverySizeTest does: $shot")
    }
}
