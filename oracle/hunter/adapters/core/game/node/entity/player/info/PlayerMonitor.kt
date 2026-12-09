package core.game.node.entity.player.info

import core.game.node.entity.player.Player
import oracle.W

/** Adapter: records the log call. */
object PlayerMonitor {
    @JvmStatic fun log(player: Player, type: LogType, details: String) { W.emit("monitorLog", type.name, details) }
}

/** Adapter: the log type ImpBoxListener names. */
enum class LogType { DUPE_ALERT }
