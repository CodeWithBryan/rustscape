package core.game.activity;
import oracle.W;
/** Adapter: the activities a case registered (the driver's "activityRegister"), by name. */
public final class ActivityManager {
    public static final java.util.HashMap<String, ActivityPlugin> ACTIVITIES = new java.util.HashMap<>();
    /** The original's body. */
    public static void register(ActivityPlugin plugin) {
        plugin.register();
        ACTIVITIES.put(plugin.getName(), plugin);
        if (!plugin.isInstanced()) {
            plugin.configure();
        }
    }
    /** The original's body; the dev-mode log of an unknown name and the stack trace are recorded. */
    public static boolean start(core.game.node.entity.player.Player player, String name, boolean login, Object... args) {
        ActivityPlugin plugin = ACTIVITIES.get(name);
        if (plugin == null) {
            W.emit("unhandledActivity", name);
            return false;
        }
        try {
            if (plugin.isInstanced()) {
                (plugin = plugin.newInstance(player)).configure();
            }
            return plugin.start(player, login, args);
        } catch (Throwable e) {
            W.emit("activityFailed", e.getClass().getSimpleName());
        }
        return false;
    }
    public static ActivityPlugin getActivity(String name) { W.emit("getActivity", name); return ACTIVITIES.get(name); }
}
