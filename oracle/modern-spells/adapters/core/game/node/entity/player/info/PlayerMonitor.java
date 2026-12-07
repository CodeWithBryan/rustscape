package core.game.node.entity.player.info;
import core.game.node.entity.player.Player;
/** Adapter: the log is recorded. */
public final class PlayerMonitor { public static void log(Player player, LogType type, String message) { oracle.W.emit("monitor", type.name(), message); } }
