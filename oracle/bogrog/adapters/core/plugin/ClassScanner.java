package core.plugin;

import oracle.W;

/** Adapter: records the defined plugin's class. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("definePlugin", plugin.getClass().getName());
        W.defined = plugin;
    }
}
