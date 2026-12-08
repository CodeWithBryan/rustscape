package core.plugin;
import oracle.W;
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) { W.emit("define_plugin", plugin.getClass().getName()); }
}
