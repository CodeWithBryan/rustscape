package content.global.skill.summoning.pet

/**
 * Adapter: the clock IncubatorTimer reads. Declared in the timer's own package, it is the `System` the unmodified
 * source names (Kotlin resolves a same-package declaration before the default java.lang import). The answer is the
 * case's "now"; each read is recorded.
 */
object System {
    @JvmStatic fun currentTimeMillis(): Long {
        oracle.W.emit("now")
        return (oracle.W.state["now"] as Number).toLong()
    }
}
