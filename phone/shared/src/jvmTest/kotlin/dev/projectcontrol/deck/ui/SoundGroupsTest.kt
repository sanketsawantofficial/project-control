package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class SoundGroupsTest {
    private val board = listOf(
        BoardSound("a", "Horn", "Memes"),
        BoardSound("b", "Song", "Music"),
        BoardSound("c", "Clap", ""),
        BoardSound("d", "Bruh", "Memes"),
    )

    @Test
    fun groupsComeInTheBoardsOrderOnce() {
        assertEquals(listOf("Memes", "Music"), soundGroups(board))
        assertEquals(emptyList(), soundGroups(listOf(BoardSound("c", "Clap"))))
    }

    @Test
    fun aGroupShowsOnlyItsSoundsAndAGoneGroupShowsAll() {
        assertEquals(listOf("a", "d"), soundsShown(board, "Memes").map { it.id })
        assertEquals(board, soundsShown(board, null))
        assertEquals(board, soundsShown(board, "Gone"))
    }
}
