package core.game.node.entity.player.info;
// PlayerMonitor.log: recorded.
public final class PlayerMonitor {
    public static void log(core.game.node.entity.player.Player player, LogType type, String text) { oracle.W.emit("dupe_alert", player.key, text); }
}
