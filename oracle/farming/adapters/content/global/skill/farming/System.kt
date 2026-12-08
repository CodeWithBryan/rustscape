package content.global.skill.farming

/** Shadows java.lang.System in the package: the case's declared clock. */
object System {
    fun currentTimeMillis(): Long = oracle.W.now()
}
