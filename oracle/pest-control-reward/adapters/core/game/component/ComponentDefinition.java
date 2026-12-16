package core.game.component;

/** Adapter: setPlugin records the registration. */
public final class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public void setPlugin(ComponentPlugin plugin) { oracle.W.emit("componentPlugin", id, plugin.getClass().getSimpleName()); }
}
