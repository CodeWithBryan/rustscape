package content.global.skill.farming.timers

/** Shadows java.lang.System and java.time.LocalTime in the package: the case's declared clock. */
object System {
    fun currentTimeMillis(): Long = oracle.W.now()
}

class LocalTime(private val minute: Int) {
    fun getMinute(): Int = minute
    companion object {
        fun now(): LocalTime = LocalTime(oracle.W.number("minute"))
    }
}
