// Where you are on the phone's deck: the page, the folder and the tool open over it.
package dev.projectcontrol.deck.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.model.Deck
import dev.projectcontrol.deck.model.Key

/** The tools that take the page's place, one at a time. (Preview is the sixth: the phone
 *  asks the PC for its pictures, so it is kept with them.) */
val PAGE_TOOLS = setOf("sounds", "chat", "plan", "focus", "levels", "stats")

/**
 * The page, folder and tool you're on. The app keeps one, so the sheet after Panic and the
 * check before going live give back the page you were on (hand test, 23 Dec), not the first.
 */
class DeckPlace {
    var page by mutableIntStateOf(0)
    /** A folder key opens its own pages; Back returns to the deck. */
    var folder by mutableStateOf<Key?>(null)
    /** The one tool open in the page's place, or none. */
    var tool by mutableStateOf<String?>(null)
        private set
    /** A tool was opened or closed here, or the first page was set. */
    var opened by mutableStateOf(false)
        private set
    private var deck: String? = null

    fun open(next: String?) {
        opened = true
        tool = next?.takeIf { it in PAGE_TOOLS }
    }

    /** The page a picture or test opens on, before anyone picks one. */
    fun opensOn(first: String?) {
        if (!opened && first != null) open(first)
    }

    fun enter(key: Key) {
        folder = key
        page = 0
    }

    fun leave() {
        folder = null
        page = 0
    }

    /** Another deck starts on its first page. A folder changed on the PC shows its new keys. */
    fun onDeck(now: Deck) {
        if (deck != null && deck != now.id) leave()
        deck = now.id
    }
}
