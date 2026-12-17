package core.game.activity;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: register (register, then configure for a non-instanced activity, as the original) and start by name. */
public final class ActivityManager {
    public static void register(ActivityPlugin plugin) {
        W.emit("registerActivity", plugin.getName());
        plugin.register();
        W.activities.put(plugin.getName(), plugin);
        if (!plugin.isInstanced()) plugin.configure();
    }
    public static boolean start(Player player, String name, boolean login, Object... args) {
        W.emit("startActivity", player, name);
        ActivityPlugin plugin = W.activities.get(name);
        if (plugin == null) return false;
        return plugin.start(player, login, args);
    }
}
