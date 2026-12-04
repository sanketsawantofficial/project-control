// The Sounds page's groups ("Memes", "Music"), as the PC set them. Group names are the
// person's own words: shown as typed, never translated.
package dev.projectcontrol.deck.ui

/** A board sound as the PC sent it: never a file or a path. */
data class BoardSound(val id: String, val name: String, val group: String = "")

/** The groups in use, in the order their first sound comes. */
fun soundGroups(sounds: List<BoardSound>): List<String> =
    sounds.map { it.group }.filter { it.isNotEmpty() }.distinct()

/** The sounds to show: all of them (null), or one group's. A group that's gone shows all. */
fun soundsShown(sounds: List<BoardSound>, group: String?): List<BoardSound> =
    if (group == null || group !in soundGroups(sounds)) sounds else sounds.filter { it.group == group }
