package core.plugin;
import oracle.W;
/** Adapter: definePlugins records each class, in order. */
public final class ClassScanner {
    public static void definePlugins(Plugin<?>... plugins) { for (Plugin<?> p : plugins) W.emit("define", p.getClass().getName()); }
    public static void definePlugin(Plugin<?> p) { W.emit("define", p.getClass().getName()); }
}
