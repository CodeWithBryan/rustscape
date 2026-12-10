package core.plugin;

/** Adapter: definePlugin runs the plugin's newInstance(null), as ClassScanner does for an OptionHandler. */
public final class ClassScanner {
    public static void definePlugin(Plugin<Object> plugin) throws Throwable {
        plugin.newInstance(null);
    }
}
