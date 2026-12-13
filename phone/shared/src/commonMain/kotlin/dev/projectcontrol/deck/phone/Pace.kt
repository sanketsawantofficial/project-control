// The phone's clock and its timers, so the parts of the phone app run the same on the
// phone (Android's main thread) and in the tests (a clock the test moves by hand).
package dev.projectcontrol.deck.phone

/** Something to do later: the same task can be called off before it runs. */
fun interface Task {
    fun run()
}

interface Pace {
    /** Milliseconds on a clock that never jumps (the phone's time since it started). */
    fun now(): Long

    /** Run [task] after [ms] on the app's one thread; 0 runs it next. Safe from any thread. */
    fun later(ms: Long, task: Task)

    /** Call off [task] wherever it waits. */
    fun cancel(task: Task)

    /** Call off everything waiting. */
    fun cancelAll()
}
