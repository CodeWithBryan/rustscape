package content.region.kandarin.gnomestronghold.dialogue

// Adapter: Kotlin's `Array.random()` (a same-package declaration wins over the default kotlin.collections
// import) draws the case's "kdraws" instead of the unseeded Random.Default.
fun <T> Array<out T>.random(): T {
    if (isEmpty()) throw NoSuchElementException("Array is empty.")
    return this[oracle.W.kotlinRandom(size)]
}
