package core.plugin;

/** Adapter: the plugin shape ActivityPlugin implements. */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
    Object fireEvent(String identifier, Object... args);
}
