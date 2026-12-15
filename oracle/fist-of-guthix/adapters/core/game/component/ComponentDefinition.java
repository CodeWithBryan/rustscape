package core.game.component;

/** Adapter: ComponentDefinition.forId(id).setPlugin records the registration. */
public class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public ComponentPlugin getPlugin() { return oracle.W.components.get(id); }
    public void setPlugin(ComponentPlugin plugin) {
        oracle.W.emit("componentPlugin", id, plugin.getClass().getSimpleName());
        oracle.W.components.put(id, plugin);
    }
}
