package core.api.utils

import core.tools.*

/* WEIGHTED_TABLE */

/** Adapter: Kotlin's shuffled() (Collections.shuffle with its unseeded Random), each swap index the case's draw. */
private fun <E> java.util.ArrayList<E>.oracleShuffled(): List<E> {
    val list = this.toMutableList()
    for (i in list.size - 1 downTo 1) java.util.Collections.swap(list, i, oracle.W.shuffleDraw(i + 1))
    return list
}
