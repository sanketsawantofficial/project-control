package dev.projectcontrol.deck.ui

import java.util.Calendar

internal actual fun monthAndDay(): Pair<Int, Int> =
    Calendar.getInstance().let { (it.get(Calendar.MONTH) + 1) to it.get(Calendar.DAY_OF_MONTH) }
