// Look › Pages on this phone (module 49): the order of a deck's pages and which show,
// kept on this phone only; and the text size, 100 to 200%.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key
import dev.projectcontrol.deck.model.Page
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/**
 * How this phone shows one deck: its pages' order (by id), the hidden ones, and the keys
 * this phone pins to its bar (by id; null: the ones pinned on the PC).
 */
data class PageLayout(
    val order: List<String> = emptyList(),
    val hidden: Set<String> = emptySet(),
    val bar: List<String>? = null,
)

/** At most this many keys sit on the bar beside Mic, Undo and Panic. */
const val BAR_PINS = 2

/** A key the bar can take, and the folder it sits in (null when it's on a page itself). */
data class BarChoice(val key: Key, val folder: String?)

/**
 * Keys that can go on the bar: the PC's pins, then the deck's keys, each followed by the
 * keys in its folders. Never a folder itself, and never a key held to use (ending the
 * stream stays a hold, never one tap on the bar).
 */
fun barChoicesWhere(deck: Deck): List<BarChoice> =
    (deck.bar.map { BarChoice(it, null) } + deck.pages.flatMap { page ->
        page.keys.flatMap { key ->
            listOf(BarChoice(key, null)) + key.pages.flatMap { inside -> inside.keys.map { BarChoice(it, key.label) } }
        }
    }).filter { it.key.kind != "group" && !it.key.hold }.distinctBy { it.key.id }

fun barChoices(deck: Deck): List<Key> = barChoicesWhere(deck).map { it.key }

/**
 * The bar's keys on this phone: its own pins if it has chosen, else the PC's, which are
 * the open page's own when it has some (plan 6.61) and the deck's otherwise.
 */
fun barKeys(deck: Deck, layout: PageLayout, page: Page? = null): List<Key> {
    val ids = layout.bar ?: return (page?.bar ?: deck.bar).filter { !it.hold }.take(BAR_PINS)
    val choices = barChoices(deck)
    return ids.mapNotNull { id -> choices.firstOrNull { it.id == id } }.take(BAR_PINS)
}

/** Pin or unpin one key on this phone; a third pin waits until one is taken off. */
fun toggleBarPin(deck: Deck, layout: PageLayout, id: String): PageLayout {
    val now = barKeys(deck, layout).map { it.id }
    return when {
        id in now -> layout.copy(bar = now - id)
        now.size >= BAR_PINS -> layout
        else -> layout.copy(bar = now + id)
    }
}

/** The text sizes Look offers, in percent. */
val TEXT_SIZES = listOf(100, 125, 150, 175, 200)

/** A text size in words, for Look and for screen readers. */
@androidx.compose.runtime.Composable
fun textSizeWords(size: Int): String = when (size) {
    100 -> t("Default")
    125 -> t("Large")
    150 -> t("Larger")
    175 -> t("Very large")
    else -> t("Largest")
} + " · $size%"

/** Sounds and Chat: pages the app adds to every deck, with ids no deck page has. */
const val SOUNDS_TAB = "@sounds"
const val CHAT_TAB = "@chat"

/** One tab on the deck's strip: a page of keys, or Sounds or Chat. */
sealed interface Tab {
    val id: String
    data class OfPage(val page: Page) : Tab { override val id get() = page.id }
    data class Extra(override val id: String) : Tab
}

/**
 * The strip as the PC sets it: pages in the deck's order, with Sounds and Chat where the
 * PC put them ("page" takes the next page); ones it leaves out follow. Hidden on the PC,
 * or Chat with no channel: not there at all.
 */
fun pcTabs(deck: Deck, pages: List<Page>, hasChat: Boolean): List<Tab> {
    val extras = buildList {
        if ("sounds" !in deck.hideTabs) add("sounds")
        if (hasChat && "chat" !in deck.hideTabs) add("chat")
    }
    val strip = mutableListOf<Tab>()
    var next = 0
    for (token in deck.tabOrder) {
        if (token == "page") {
            if (next < pages.size) strip += Tab.OfPage(pages[next++])
        } else if (token in extras && strip.none { it.id == "@$token" }) {
            strip += Tab.Extra("@$token")
        }
    }
    pages.drop(next).forEach { strip += Tab.OfPage(it) }
    extras.filter { e -> strip.none { it.id == "@$e" } }.forEach { strip += Tab.Extra("@$it") }
    return strip
}

/** The phone's tools that share the row with the pages (plan 6.25), in a new deck's order. */
val ROW_TOOLS = listOf("preview", "plan", "focus", "levels", "stats")

/** One place on the row: a tab, one of the phone's tools, or a short line. */
sealed interface RowItem {
    data class OfTab(val tab: Tab) : RowItem
    data class Tool(val name: String) : RowItem
    data object Line : RowItem
}

/**
 * The row as the PC sets it in Edit deck (plan 6.25): the strip's tabs, the tools and the
 * lines in the PC's order. Pages the order leaves out go before the first tool; tools it
 * leaves out go at the end. Tools hidden on the PC, or not `available` here, aren't
 * there; a line never starts or ends the row, and never sits beside another. A PC that
 * sets no lines gets one before the tools, as the row always had.
 */
fun pcRow(deck: Deck, strip: List<Tab>, available: (String) -> Boolean): List<RowItem> {
    val tokens = deck.tabOrder.filter { it == "page" || it == "line" || it == "sounds" || it == "chat" || it in ROW_TOOLS }
    val pages = strip.filterIsInstance<Tab.OfPage>()
    val byId = strip.associateBy { it.id }
    val out = mutableListOf<RowItem>()
    var next = 0
    val seen = mutableSetOf<String>()
    for (token in tokens) {
        when (token) {
            "page" -> if (next < pages.size) out += RowItem.OfTab(pages[next++])
            "line" -> out += RowItem.Line
            "sounds", "chat" -> if (seen.add(token)) byId["@$token"]?.let { out += RowItem.OfTab(it) }
            else -> if (seen.add(token)) out += RowItem.Tool(token)
        }
    }
    // Pages the order leaves out: before the first tool, as on the PC
    val firstTool = out.indexOfFirst { it is RowItem.Tool }.let { if (it < 0) out.size else it }
    out.addAll(firstTool, pages.drop(next).map { RowItem.OfTab(it) })
    for (extra in listOf("sounds", "chat")) if (seen.add(extra)) byId["@$extra"]?.let { out += RowItem.OfTab(it) }
    val noLines = "line" !in tokens
    for (tool in ROW_TOOLS) if (seen.add(tool)) {
        if (noLines && out.none { it is RowItem.Tool }) out += RowItem.Line
        out += RowItem.Tool(tool)
    }
    return tidyLines(out.filter { it !is RowItem.Tool || (it.name !in deck.hideTabs && available(it.name)) })
}

/** Lines only between things: none first or last, never two side by side. */
fun tidyLines(row: List<RowItem>): List<RowItem> = row.filterIndexed { i, item ->
    item !is RowItem.Line || (row.take(i).any { it !is RowItem.Line } && row[i - 1] !is RowItem.Line && row.drop(i + 1).any { it !is RowItem.Line })
}

/**
 * Every tab in this phone's order: tabs this phone has placed take the places they held
 * on the PC's strip, in the phone's order; the rest stay where the PC put them.
 */
fun orderedTabs(strip: List<Tab>, layout: PageLayout): List<Tab> {
    val placed = layout.order.mapNotNull { id -> strip.firstOrNull { it.id == id } }.distinct()
    if (placed.isEmpty()) return strip
    val slots = strip.withIndex().filter { it.value in placed }.map { it.index }
    val out = strip.toMutableList()
    slots.forEachIndexed { i, slot -> out[slot] = placed[i] }
    return out
}

/** The tabs this phone shows: in order, without hidden ones, and never without a page. */
fun shownTabs(strip: List<Tab>, layout: PageLayout): List<Tab> {
    val ordered = orderedTabs(strip, layout)
    val shown = ordered.filter { it.id !in layout.hidden }
    return if (shown.any { it is Tab.OfPage }) shown else listOfNotNull(ordered.firstOrNull { it is Tab.OfPage }) + shown
}

/** Move one tab earlier (`by` = -1) or later (+1) on this phone. */
fun moveTab(strip: List<Tab>, layout: PageLayout, id: String, by: Int): PageLayout {
    val ids = orderedTabs(strip, layout).map { it.id }.toMutableList()
    val from = ids.indexOf(id)
    val to = from + by
    if (from < 0 || to !in ids.indices) return layout
    ids.add(to, ids.removeAt(from))
    return layout.copy(order = ids)
}

/** Show or hide one tab on this phone; the last page showing can't be hidden. */
fun toggleTab(strip: List<Tab>, layout: PageLayout, id: String): PageLayout {
    if (id in layout.hidden) return layout.copy(hidden = layout.hidden - id)
    val tab = strip.firstOrNull { it.id == id } ?: return layout
    val pagesShowing = strip.count { it is Tab.OfPage && it.id !in layout.hidden }
    return if (tab is Tab.OfPage && pagesShowing <= 1) layout else layout.copy(hidden = layout.hidden + id)
}

/** A tab's name as the phone says it. */
@Composable
fun tabName(tab: Tab): String = when (tab) {
    is Tab.OfPage -> tab.page.name
    is Tab.Extra -> t(if (tab.id == CHAT_TAB) "Chat" else "Sounds")
}

/** Every deck's layout, as this phone keeps it. */
fun encodeLayouts(layouts: Map<String, PageLayout>): String = JsonObject(
    layouts.mapValues { (_, layout) ->
        JsonObject(
            buildMap {
                put("order", JsonArray(layout.order.map { JsonPrimitive(it) }))
                put("hidden", JsonArray(layout.hidden.map { JsonPrimitive(it) }))
                layout.bar?.let { bar -> put("bar", JsonArray(bar.map { JsonPrimitive(it) })) }
            },
        )
    },
).toString()

fun decodeLayouts(text: String?): Map<String, PageLayout> = runCatching {
    val all = kotlinx.serialization.json.Json.parseToJsonElement(text ?: return emptyMap()) as JsonObject
    all.mapValues { (_, value) ->
        val layout = value as JsonObject
        fun ids(name: String) = (layout[name] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }
        PageLayout(ids("order"), ids("hidden").toSet(), if (layout["bar"] is JsonArray) ids("bar") else null)
    }
}.getOrDefault(emptyMap())

/** Look › Bar keys: tap a key to pin it to this phone's bar, or tap again to take it off. */
@Composable
fun BarEditor(deck: Deck, layout: PageLayout, onLayout: (PageLayout) -> Unit) {
    val pinned = barKeys(deck, layout).map { it.id }
    Column(Modifier.padding(top = Space.x1), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
        barChoicesWhere(deck).forEach { (key, folder) ->
            val on = key.id in pinned
            Row(
                Modifier.background(Midnight.surface1, Shapes.s).padding(horizontal = Space.x2),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.x2),
            ) {
                BasicText(
                    (if (folder != null) "$folder › " else "") + key.label + if (on) " (" + t("on the bar") + ")" else "",
                    modifier = Modifier.weight(1f),
                    style = TextRole.bodyL,
                )
                if (on || pinned.size < BAR_PINS) {
                    SmallButton(if (on) t("Unpin") else t("Pin"), null) { onLayout(toggleBarPin(deck, layout, key.id)) }
                }
            }
        }
        if (layout.bar != null) SmallButton(t("Use the PC's pins"), null) { onLayout(layout.copy(bar = null)) }
    }
}

@Composable
private fun SmallButton(words: String, label: String?, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextRole.bodyL,
        modifier = Modifier
            .then(if (label != null) Modifier.semantics { contentDescription = label } else Modifier)
            .background(Midnight.surface3, Shapes.s)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = Space.x4, vertical = Space.x3),
    )
}
