package core.plugin;
import oracle.W;
/** definePlugin is recorded with the plugin's class. */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) { W.emit("definePlugin", plugin.getClass().getName()); }
}
