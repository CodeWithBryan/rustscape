package core.game.activity;
import core.game.node.entity.player.Player;
/** Adapter: start is recorded and answers true. */
public final class ActivityManager {
    public static boolean start(Player player, String name, boolean login, Object... args) { oracle.W.emit("activityStart", oracle.W.label(player), name, login, args.length); return true; }
}
