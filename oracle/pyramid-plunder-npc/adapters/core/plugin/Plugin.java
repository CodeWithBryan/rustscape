package core.plugin;

/** Adapter: the plugin interface's two members. */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;

    Object fireEvent(String identifier, Object... args);
}
