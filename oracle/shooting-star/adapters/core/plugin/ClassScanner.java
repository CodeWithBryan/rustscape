package core.plugin;
import oracle.W;
/** Adapter: definePlugin records the class and runs its newInstance(null). */
public final class ClassScanner {
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("definePlugin", plugin.getClass().getSimpleName());
        try { ((Plugin<Object>) plugin).newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
    }
}
