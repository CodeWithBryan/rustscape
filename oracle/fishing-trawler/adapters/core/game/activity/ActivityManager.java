package core.game.activity;

import java.util.HashMap;
import java.util.Map;
import oracle.W;

/** Adapter: register (the original's body: register(), keep by name, configure() unless instanced) and lookup. */
public final class ActivityManager {
    public static final Map<String, ActivityPlugin> ACTIVITIES = new HashMap<>();
    public static void register(ActivityPlugin plugin) {
        W.emit("registerActivity", plugin.getName());
        plugin.register();
        ACTIVITIES.put(plugin.getName(), plugin);
        if (!plugin.isInstanced()) {
            plugin.configure();
        }
    }
    public static ActivityPlugin getActivity(String name) { return ACTIVITIES.get(name); }
}
