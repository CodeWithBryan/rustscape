package content.global.skill.cooking.fermenting

/**
 * Adapter: the clock Vat and BrewGrowth read. Declared in their own package, it is the `System` the unmodified sources
 * name (Kotlin resolves a same-package declaration before the default java.lang import). The answer is the case's
 * "now"; each read is recorded.
 */
object System {
    @JvmStatic fun currentTimeMillis(): Long {
        oracle.W.emit("now")
        return (oracle.W.state["now"] as Number).toLong()
    }
}
