package core.game.component;
/** Adapter: put(id, plugin) records the plugin's class by interface, for the driver. */
public class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) {
        oracle.W.componentPlugins.put(id, plugin);
        oracle.W.emit("componentPut", id, plugin.getClass().getName());
    }
}
