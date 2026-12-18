package core.plugin;

/** Adapter: definePlugin records the plugin's class and runs its newInstance(null), as the scanner does. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) throws Throwable {
        oracle.W.emit("define_plugin", plugin.getClass().getName());
        plugin.newInstance(null);
    }

    private ClassScanner() {}
}
