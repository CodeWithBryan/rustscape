package core.plugin;
/** Adapter: the plugin interface's newInstance and fireEvent (abstract in the original; nothing here calls the default). */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
    default Object fireEvent(String identifier, Object... args) { return null; }
}
