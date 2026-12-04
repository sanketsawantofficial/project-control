// Look › Pages on this phone (module 49): the order of a deck's pages and which show,
// kept on this phone only; and the text size, 100 to 200%.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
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

/**
 * Keys that can go on the bar: the PC's pins, then the deck's keys. Never a folder, and
 * never a key held to use (ending the stream stays a hold, never one tap on the bar).
 */
fun barChoices(deck: Deck): List<Key> =
    (deck.bar + deck.pages.flatMap { it.keys }).filter { it.kind != "group" && !it.hold }.distinctBy { it.id }

/** The bar's keys on this phone: its own pins if it has chosen, else the PC's. */
fun barKeys(deck: Deck, layout: PageLayout): List<Key> {
    val ids = layout.bar ?: return deck.bar.filter { !it.hold }.take(BAR_PINS)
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

/** Every page in this phone's order: ones it hasn't seen yet go last, as the deck has them. */
fun orderedPages(pages: List<Page>, layout: PageLayout): List<Page> {
    val known = layout.order.mapNotNull { id -> pages.firstOrNull { it.id == id } }
    return known + pages.filter { it !in known }
}

/** The pages the deck shows: in order, without the hidden ones, never none at all. */
fun arrangePages(pages: List<Page>, layout: PageLayout): List<Page> {
    val ordered = orderedPages(pages, layout)
    return ordered.filter { it.id !in layout.hidden }.ifEmpty { ordered.take(1) }
}

/** Move one page earlier (`by` = -1) or later (+1). */
fun movePage(pages: List<Page>, layout: PageLayout, id: String, by: Int): PageLayout {
    val ids = orderedPages(pages, layout).map { it.id }.toMutableList()
    val from = ids.indexOf(id)
    val to = from + by
    if (from < 0 || to !in ids.indices) return layout
    ids.add(to, ids.removeAt(from))
    return layout.copy(order = ids)
}

/** Show or hide one page; the last page showing can't be hidden. */
fun togglePage(pages: List<Page>, layout: PageLayout, id: String): PageLayout {
    if (id in layout.hidden) return layout.copy(hidden = layout.hidden - id)
    val showing = pages.count { it.id !in layout.hidden }
    return if (showing <= 1) layout else layout.copy(hidden = layout.hidden + id)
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

/** The list in Look: each page with Earlier, Later and Show or Hide. */
@Composable
fun PagesEditor(pages: List<Page>, layout: PageLayout, onLayout: (PageLayout) -> Unit) {
    val ordered = orderedPages(pages, layout)
    Column(Modifier.padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        ordered.forEachIndexed { index, page ->
            val hidden = page.id in layout.hidden
            Row(
                Modifier.background(Midnight.surface1, RoundedCornerShape(10.dp)).padding(horizontal = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                BasicText(
                    page.name + if (hidden) " (" + t("hidden") + ")" else "",
                    modifier = Modifier.weight(1f),
                    style = TextStyle(color = if (hidden) Midnight.text3 else Midnight.text, fontSize = 15.sp),
                )
                if (index > 0) SmallButton("↑", t("Earlier")) { onLayout(movePage(pages, layout, page.id, -1)) }
                if (index < ordered.lastIndex) SmallButton("↓", t("Later")) { onLayout(movePage(pages, layout, page.id, 1)) }
                SmallButton(if (hidden) t("Show") else t("Hide"), null) { onLayout(togglePage(pages, layout, page.id)) }
            }
        }
    }
}

/** Look › Bar keys: tap a key to pin it to this phone's bar, or tap again to take it off. */
@Composable
fun BarEditor(deck: Deck, layout: PageLayout, onLayout: (PageLayout) -> Unit) {
    val pinned = barKeys(deck, layout).map { it.id }
    Column(Modifier.padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        barChoices(deck).forEach { key ->
            val on = key.id in pinned
            Row(
                Modifier.background(Midnight.surface1, RoundedCornerShape(10.dp)).padding(horizontal = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                BasicText(
                    key.label + if (on) " (" + t("on the bar") + ")" else "",
                    modifier = Modifier.weight(1f),
                    style = TextStyle(color = Midnight.text, fontSize = 15.sp),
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
        style = TextStyle(color = Midnight.text, fontSize = 15.sp),
        modifier = Modifier
            .then(if (label != null) Modifier.semantics { contentDescription = label } else Modifier)
            .background(Midnight.surface3, RoundedCornerShape(8.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
    )
}
