package core.game.world.repository

import oracle.W

/** Adapter: every news line recorded (each form sends icon 12, colour CC6600). */
object Repository {
    @JvmStatic fun sendNews(string: String) { W.emit("news", string) }
}
