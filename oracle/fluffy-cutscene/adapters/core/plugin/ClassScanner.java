package core.plugin;
/** Adapter: definePlugin records the class and runs its newInstance(null), as the scanner does. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        oracle.W.emit("definePlugin", plugin.getClass().getName());
        try {
            plugin.newInstance(null);
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
}
