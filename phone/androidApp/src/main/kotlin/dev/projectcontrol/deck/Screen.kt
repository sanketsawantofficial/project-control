// The phone app's screens before the deck: pairing, reaching the PC, and its problems.
package dev.projectcontrol.deck

sealed interface Screen {
    data object Unpaired : Screen
    /** Skip for now: an example deck before pairing. */
    data object Sample : Screen
    /** `known`: the PC this phone is paired with, so its deck may show meanwhile. */
    data class Reaching(val pcName: String, val known: Boolean = false) : Screen
    /** `paired`: this phone still knows a PC. Without one there is nothing to forget.
     *  `answered`: the PC itself said no, so the Wi-Fi is fine and isn't on the list to check.
     *  `stranger`: the app that answered isn't the one this phone paired with. */
    data class Problem(val words: String, val canRetry: Boolean, val paired: Boolean = true, val answered: Boolean = false, val trying: Boolean = false, val stranger: Boolean = false) : Screen
    data object Live : Screen
    data object Looking : Screen
    data class Choosing(val pcs: List<FoundPc>) : Screen
    data class Code(val digits: String, val pcName: String) : Screen
}
