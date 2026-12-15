package core.game.component;
import oracle.W;
/** Adapter: ComponentDefinition.put recorded, the plugin kept by id for the driver. */
public final class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) {
        W.emit("component", id, plugin.getClass().getSimpleName());
        W.components.put(id, plugin);
    }
}
