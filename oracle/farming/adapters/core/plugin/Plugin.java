package core.plugin;
/** Adapter: newInstance only. */
public interface Plugin<T> { Plugin<T> newInstance(T arg) throws Throwable; }
