package dev.projectcontrol.deck.ui

/**
 * The phone's own short log (plan 6.74): connects, drops and problems, with the time, for a
 * report when something goes wrong. Only the app's own steps: never chat, keys pressed,
 * sounds, pairing secrets or the PC's address. Kept in memory, the newest 200 lines.
 */
class PhoneLog(private val most: Int = 200) {
    private val lines = ArrayDeque<String>()

    fun add(time: String, what: String) {
        lines.addLast("$time  ${what.lines().first().take(160)}")
        while (lines.size > most) lines.removeFirst()
    }

    fun text(app: String, version: String): String = buildString {
        append("$app $version, this phone's log (oldest first)\n\n")
        if (lines.isEmpty()) append("Nothing happened yet.\n")
        lines.forEach { append(it).append('\n') }
    }
}
