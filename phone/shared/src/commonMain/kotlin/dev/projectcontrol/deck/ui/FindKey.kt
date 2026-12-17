// Find a key (flow review item 46): type part of a key's name to find it on any page or
// in any folder of the deck, and tap it to run it there. A key held to use (ending the
// stream) is never run from here: its page opens, and it's held there as always.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Page

/** A key that matches, the page it's on, and its folder when it sits in one. */
data class FoundKey(val key: Key, val page: Page, val folder: Key? = null)

/** The most keys the list shows: a longer list is a sign to type more. */
const val FOUND_MOST = 30

/**
 * The keys on [pages] (and in their folders) whose name holds [typed], ignoring case:
 * names that start with it first, then the rest, each in deck order. Nothing typed finds
 * nothing. A folder is found too, by its own name; a key with no name never is.
 */
fun findKeys(pages: List<Page>, typed: String): List<FoundKey> {
    val words = typed.trim().lowercase()
    if (words.isEmpty()) return emptyList()
    val all = pages.flatMap { page ->
        page.keys.flatMap { key ->
            listOf(FoundKey(key, page)) + key.pages.flatMap { inside -> inside.keys.map { FoundKey(it, inside, key) } }
        }
    }.filter { it.key.label.isNotBlank() && it.key.kind != "none" }.distinctBy { it.key.id }
    val matching = all.filter { found -> names(found.key).any { words in it } }
    val (starting, rest) = matching.partition { found -> names(found.key).any { it.startsWith(words) } }
    return (starting + rest).take(FOUND_MOST)
}

/** A key's names in lower case: its own, and each way it takes turns between. */
private fun names(key: Key): List<String> = (listOf(key.label) + key.ways.map { it.label }).map { it.lowercase() }

/** Where a found key is, in words: its page, and its folder when it has one. */
fun foundWhere(found: FoundKey): String = found.folder?.let { "${it.label} › ${found.page.name}" } ?: found.page.name

/** Whether a tap on the found key runs it here, or only opens its page. */
fun runsFromFind(key: Key): Boolean = !key.hold

@Composable
fun FindKeySheet(pages: List<Page>, onPick: (FoundKey) -> Unit, onClose: () -> Unit) {
    BottomSheet(t("Find a key"), onClose = onClose) {
        var typed by remember { mutableStateOf("") }
        val typing = remember { MutableInteractionSource() }
        val focused by typing.collectIsFocusedAsState()
        val focus = remember { FocusRequester() }
        LaunchedEffect(Unit) { runCatching { focus.requestFocus() } }
        val boxWords = t("Type a key's name")
        Column(verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            BasicTextField(
                typed,
                { typed = it.take(40) },
                interactionSource = typing,
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    .focusRequester(focus)
                    .semantics { contentDescription = boxWords }
                    .background(Midnight.surface1, Shapes.s)
                    .border(if (focused) 2.dp else 1.dp, if (focused) Midnight.accent else Midnight.line2, Shapes.s)
                    .padding(Space.x3),
                singleLine = true,
                textStyle = TextRole.bodyL,
                cursorBrush = SolidColor(Midnight.accent),
                decorationBox = { field ->
                    if (typed.isEmpty()) BasicText(boxWords, style = TextRole.muted)
                    field()
                },
            )
            val found = findKeys(pages, typed)
            when {
                typed.isBlank() -> BasicText(t("Keys in folders show up too."), style = TextRole.muted)
                found.isEmpty() -> BasicText(t("No key has that name."), style = TextRole.muted)
            }
            for (each in found) FoundRow(each) { onPick(each) }
        }
    }
}

@Composable
private fun FoundRow(found: FoundKey, onTap: () -> Unit) {
    val where = foundWhere(found)
    val hint = if (runsFromFind(found.key)) null else t("Hold it on its page")
    val spoken = listOfNotNull(found.key.label, where, hint).joinToString(". ")
    Row(
        Modifier.fillMaxWidth().heightIn(min = 56.dp)
            .background(Midnight.surface1, Shapes.s)
            .clickable(role = Role.Button, onClick = onTap)
            .semantics(mergeDescendants = true) { contentDescription = spoken }
            .padding(horizontal = Space.x3, vertical = Space.x2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x3),
    ) {
        if (found.key.icon.isNotEmpty()) Icon(found.key.icon, Midnight.text, 24.dp)
        Column(Modifier.weight(1f)) {
            BasicText(found.key.label, style = TextRole.bodyL)
            BasicText(listOfNotNull(where, hint).joinToString(" · "), style = TextRole.muted)
        }
    }
}
