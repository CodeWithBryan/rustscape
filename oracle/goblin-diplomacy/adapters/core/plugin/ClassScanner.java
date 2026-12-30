package core.plugin;
/** Adapter: definePlugin is recorded; a plugin without a manifest is newInstance(null)ed, as the original's body does
 * (GoblinMailPlugin has none). */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) throws Throwable {
        oracle.W.emit("definePlugin", plugin.getClass().getName());
        plugin.newInstance(null);
    }
}
