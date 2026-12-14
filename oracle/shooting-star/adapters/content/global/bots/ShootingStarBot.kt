package content.global.bots

import oracle.W

/** Adapter: each bot is numbered in construction order; its state answers come from the case's declared `bots` (number -> "idle", "mining" or other). */
class ShootingStarBot(val number: Int) {
    private fun state(): String = (W.`object`("bots")[number.toString()] as String?) ?: "idle"
    fun activate(instant: Boolean) { W.emit("botActivate", number, instant) }
    fun sleep() { W.emit("botSleep", number) }
    fun isMining(): Boolean { val v = state() == "mining"; W.emit("botIsMining", number, v); return v }
    fun isIdle(): Boolean { val v = state() == "idle"; W.emit("botIsIdle", number, v); return v }
    companion object {
        private var made = 0
        fun new(): ShootingStarBot { W.emit("newBot", made); return ShootingStarBot(made++) }
    }
}
