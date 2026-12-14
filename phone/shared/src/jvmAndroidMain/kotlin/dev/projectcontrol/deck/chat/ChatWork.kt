// The chat readers' background work, on coroutines (plan 5.25): Kotlin's own way to run
// work that waits without holding a thread, and that stops cleanly, mid-wait included.
package dev.projectcontrol.deck.chat

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

/** One reader's work: cancelled as a whole when the reader stops. */
internal fun chatWork(): CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
