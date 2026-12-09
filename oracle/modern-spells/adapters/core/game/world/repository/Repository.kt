package core.game.world.repository
import core.game.node.entity.player.Player
/** Adapter: never reached by the corpus. */
object Repository { @JvmStatic fun getPlayerByName(name: String): Player? = throw IllegalStateException("not covered") }
