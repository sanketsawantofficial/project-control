// Tall bar keys (final design, "Edit deck: a bar key"): a bar key set in the PC's Edit deck
// to stand 2 or 3 keys tall takes the places under it in its column, and the keys after it
// fill the next free places, left to right and top to bottom.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.Key

/** A key's place in a page with tall bars: its column and row from 0, and how many rows it takes. */
data class Placed(val key: Key, val column: Int, val row: Int, val tall: Int)

/** How tall a key stands: a bar key's Keys tall, 1 for any other key. */
fun tallOf(key: Key): Int = if (key.kind in SLIDER_KINDS) key.bar.tall.coerceIn(1, 3) else 1

/** The page has a bar key set to stand taller than one key. */
fun hasTallBars(keys: List<Key>): Boolean = keys.any { tallOf(it) > 1 }

/** Each key's place, in order, `across` keys a row; a tall key takes the places under it. */
fun packKeys(keys: List<Key>, across: Int, tall: (Key) -> Int = ::tallOf): List<Placed> {
    val columns = across.coerceAtLeast(1)
    val taken = mutableSetOf<Pair<Int, Int>>()
    var at = 0
    return keys.map { key ->
        while ((at / columns to at % columns) in taken) at++
        val row = at / columns
        val column = at % columns
        val rows = tall(key).coerceIn(1, 3)
        for (r in 0 until rows) taken += (row + r) to column
        at++
        Placed(key, column, row, rows)
    }
}

/** How many rows the packed keys take. */
fun packedRows(placed: List<Placed>): Int = placed.maxOfOrNull { it.row + it.tall } ?: 0

/** A page with tall bars, scrolled as the grid is; each key drawn by [tile] at its height. */
@Composable
internal fun TallKeyGrid(
    keys: List<Key>,
    across: Int,
    width: Int,
    keyHeight: Int,
    gap: Int,
    modifier: Modifier = Modifier,
    tile: @Composable (Key, Int) -> Unit,
) {
    val placed = packKeys(keys, across)
    val keyWidth = (width - gap * (across - 1)) / across.coerceAtLeast(1)
    val rows = packedRows(placed)
    Box(modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        Box(Modifier.fillMaxWidth().height((rows * (keyHeight + gap) - gap).coerceAtLeast(0).dp)) {
            for (place in placed) {
                val height = keyHeight * place.tall + gap * (place.tall - 1)
                Box(
                    Modifier
                        .offset((place.column * (keyWidth + gap)).dp, (place.row * (keyHeight + gap)).dp)
                        .width(keyWidth.dp)
                        .height(height.dp),
                ) { tile(place.key, height) }
            }
        }
    }
}
