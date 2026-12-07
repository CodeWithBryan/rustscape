package core.plugin;
import oracle.W;
/** Adapter: definePlugin records the class and runs newInstance(null), as an ACTION plugin's. */
public final class ClassScanner {
    @SuppressWarnings({"unchecked", "rawtypes"})
    public static void definePlugin(Plugin plugin) {
        W.emit("definePlugin", plugin.getClass().getName());
        try {
            plugin.newInstance(null);
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
}
