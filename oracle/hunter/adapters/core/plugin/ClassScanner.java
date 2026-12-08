package core.plugin;
import oracle.W;
/** Adapter: definePlugin records the class and runs newInstance(null), as the original does for an ACTION plugin. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("definePlugin", plugin.getClass().getName());
        W.defined.add(plugin);
        try {
            plugin.newInstance(null);
        } catch (Throwable e) {
            W.emit("definePluginFailed", e.getClass().getName());
        }
    }
}
