package core.game.world.repository

import oracle.W

/** Adapter: sendNews recorded (the original's overloads all send with icon 12 and colour CC6600). */
object Repository {
    @JvmStatic
    fun sendNews(string: String) { W.emit("sendNews", string) }
}
