// Kotlin's IntArray.random() for content in content.region.asgarnia.burthorpe.dialogue (a same-package declaration
// wins over the default kotlin.collections import): recorded as "kotlinRandom" (the array's size) and answered from
// the case's "kdraws" in order, as content/global/dialogue/KotlinRandom.kt does for Array.random().
package content.region.asgarnia.burthorpe.dialogue

fun IntArray.random(): Int {
    if (isEmpty()) throw NoSuchElementException("Array is empty.")
    oracle.Rec.emit("kotlinRandom", size)
    return this[content.global.dialogue.KotlinRandomDraws.next()]
}
