package core.plugin;
/** Adapter: the plugin interface. */
public interface Plugin<T> {
    Object fireEvent(String identifier, Object... args);
}
