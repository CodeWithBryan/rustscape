package core.plugin;
/** Adapter: definePlugin calls the plugin's newInstance (an ACTION plugin, no manifest). */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        try {
            plugin.newInstance(null);
        } catch (Throwable t) {
            throw new RuntimeException(t);
        }
    }
}
