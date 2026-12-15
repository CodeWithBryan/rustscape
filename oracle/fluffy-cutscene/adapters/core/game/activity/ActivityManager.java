package core.game.activity;
import core.game.node.entity.player.Player;
/** Adapter: register and start are recorded. */
public final class ActivityManager {
    public static void register(ActivityPlugin plugin) { oracle.W.emit("activityRegister", plugin.getClass().getName(), plugin.getName()); }
    public static boolean start(Player player, String name, boolean login, Object... args) { oracle.W.emit("activityStart", name, login, args.length); return true; }
}
