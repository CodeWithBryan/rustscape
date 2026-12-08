package content.global.skill.hunter.tracking

// Adapter: the tracking classes' Kotlin `Collection.random()` (a same-package
// declaration wins over the default kotlin.collections import) draws the
// case's "kdraws" instead of the unseeded Random.Default.
fun <T> Collection<T>.random(): T {
    if (isEmpty()) throw NoSuchElementException("Collection is empty.")
    return elementAt(oracle.W.kotlinRandom(size))
}
