package core.plugin;
import oracle.W;
/** Adapter: definePlugin records the class's simple name and runs its newInstance(null). */
public final class ClassScanner {
    @SuppressWarnings("unchecked")
    public static void definePlugin(Plugin<?> plugin) {
        W.emit("plugin", plugin.getClass().getSimpleName());
        try { ((Plugin<Object>) plugin).newInstance(null); } catch (Throwable t) { throw new RuntimeException(t); }
    }
}
