package core.plugin;
/** Adapter: the plugin interface's newInstance. */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
}
