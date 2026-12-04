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

class JobScreensTest {
    @Test
    fun streamTimeIsHoursMinutesSeconds() {
        assertEquals("0:05", streamTimeWords(5))
        assertEquals("12:05", streamTimeWords(725))
        assertEquals("1:02:05", streamTimeWords(3725))
    }

    @Test
    fun liveTimeComesOnlyFromObsWhileLive() {
        val numbers = kotlinx.serialization.json.buildJsonObject { put("liveFor", kotlinx.serialization.json.JsonPrimitive(60)) }
        assertEquals(62, liveSeconds(numbers, live = true, sinceArrivedMs = 2500))
        assertEquals(null, liveSeconds(numbers, live = false, sinceArrivedMs = 0), "off air: no time")
        assertEquals(null, liveSeconds(null, live = true, sinceArrivedMs = 0), "before OBS says: no guess")
    }
}
