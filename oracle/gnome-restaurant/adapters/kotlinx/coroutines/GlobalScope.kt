package kotlinx.coroutines

import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.startCoroutine

// Adapter: GlobalScope.launch runs its block at once on the calling thread (the original's runs on a
// worker); a failure is the coroutine's (recorded), never the caller's.
interface CoroutineScope

object GlobalScope : CoroutineScope

fun CoroutineScope.launch(block: suspend CoroutineScope.() -> Unit): Any? {
    oracle.W.emit("launch")
    block.startCoroutine(this, Continuation(EmptyCoroutineContext) { result ->
        result.exceptionOrNull()?.let { oracle.W.emit("launchFailed", oracle.Oracle.failure(it)) }
    })
    return null
}
