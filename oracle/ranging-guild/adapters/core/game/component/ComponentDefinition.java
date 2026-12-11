package core.game.component;
import oracle.W;
/** Adapter: setPlugin recorded and kept for the case. */
public final class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public void setPlugin(ComponentPlugin plugin) {
        W.emit("componentPlugin", id, plugin.getClass().getSimpleName());
        W.components.put(id, plugin);
    }
}
