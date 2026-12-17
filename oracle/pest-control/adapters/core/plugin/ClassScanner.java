package core.plugin;

/** Adapter: definePlugin records the plugin's class and runs its newInstance, as the original does. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        oracle.W.emit("definePlugin", plugin.getClass().getSimpleName());
        oracle.W.plugins.put(plugin.getClass().getSimpleName(), plugin);
        try {
            plugin.newInstance(null);
        } catch (Throwable t) {
            throw new RuntimeException(t);
        }
    }
}
