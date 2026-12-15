// Kotlin's Array.random() for content in content.global.dialogue (a same-package declaration wins over the default
// kotlin.collections import): instead of the unseeded Random.Default it is recorded as "kotlinRandom" (the array's
// size) and answered from the case's "kdraws" in order (0 once they are used up; the count restarts with each case's
// own list). Natively a generator separate from RandomFunction.RANDOM (docs/content-porting.md: generators stay
// separate).
package content.global.dialogue

fun <T> Array<out T>.random(): T {
    if (isEmpty()) throw NoSuchElementException("Array is empty.")
    oracle.Rec.emit("kotlinRandom", size)
    return this[KotlinRandomDraws.next()]
}

object KotlinRandomDraws {
    private var list: Any? = null
    private var drawn = 0

    fun next(): Int {
        val draws = oracle.Oracle.worldValue("kdraws")
        if (draws !== list) {
            list = draws
            drawn = 0
        }
        val all = draws as? List<*> ?: return 0
        return if (drawn < all.size) oracle.Rec.n(all[drawn++]) else 0
    }
}
