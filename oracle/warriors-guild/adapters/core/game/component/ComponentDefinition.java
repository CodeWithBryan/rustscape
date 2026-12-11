package core.game.component;
import oracle.W;
/** Adapter: put recorded, the plugin kept. */
public final class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) { W.emit("component", id); oracle.Oracle.component = plugin; }
}
