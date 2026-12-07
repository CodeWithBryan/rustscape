package core.plugin;
/** Adapter: the plugin interface. */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
    default Object fireEvent(String identifier, Object... args) { return null; }
}
