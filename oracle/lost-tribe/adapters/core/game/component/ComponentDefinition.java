package core.game.component;

/** Adapter: ComponentDefinition.put(id, plugin), recorded "componentDef". Not a port. */
public final class ComponentDefinition {
    public static void put(int id, ComponentPlugin plugin) { oracle.W.emit("componentDef", id); }
}
