package core.plugin;

/** Adapter: Plugin's members LonghallStageZone implements. Not a port. */
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
    Object fireEvent(String identifier, Object... args);
}
