package core.game.component;
import oracle.W;
/** Adapter: records the registration and keeps the plugin. */
public final class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) { W.component(id, plugin); }
}
