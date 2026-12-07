package core.game.component;
// forId(id).setPlugin(plugin) is recorded.
public class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public void setPlugin(ComponentPlugin plugin) { oracle.W.emit("component_plugin", id, plugin.getClass().getName()); }
}
