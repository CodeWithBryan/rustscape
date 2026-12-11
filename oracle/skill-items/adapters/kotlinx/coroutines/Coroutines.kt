package kotlinx.coroutines

import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.startCoroutine

/** Adapter: kotlinx.coroutines is not on the oracle's classpath. A scope, and the one global scope. */
interface CoroutineScope
object GlobalScope : CoroutineScope
/** Adapter: launch's answer (unused by the content compiled here). */
interface Job

/**
 * Adapter: `launch` runs the block in line, to its end, on the caller's thread (the original's runs on a
 * Dispatchers.Default thread, concurrently with the caller): a failure in the block is rethrown.
 */
fun CoroutineScope.launch(block: suspend CoroutineScope.() -> Unit): Job {
    var failure: Throwable? = null
    block.startCoroutine(this, Continuation(EmptyCoroutineContext) { r -> failure = r.exceptionOrNull() })
    failure?.let { throw it }
    return object : Job {}
}
