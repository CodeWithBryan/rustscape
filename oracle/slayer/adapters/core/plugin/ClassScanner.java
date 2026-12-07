package core.plugin;
import oracle.W;
/** Adapter: definePlugin runs the plugin's newInstance. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("definePlugin", plugin.getClass().getSimpleName());
        W.plugins.add(plugin);
        try { ((Plugin<Object>) plugin).newInstance(null); } catch (Throwable t) { throw new IllegalStateException(t); }
    }
    public static void definePlugins(Plugin<?>... plugins) {
        for (Plugin<?> p : plugins) definePlugin(p);
    }
}
