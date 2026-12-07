package core.game.component;
/** Adapter: put keeps the plugin for the driver. */
public final class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) { oracle.W.component = plugin; }
}
