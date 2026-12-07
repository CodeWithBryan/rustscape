package core.game.component;

import oracle.W;

/** Adapter: setPlugin is recorded and kept (InterfaceManager.open runs it). */
public final class ComponentDefinition {
    private final int id;
    private ComponentDefinition(int id) { this.id = id; }
    public static ComponentDefinition forId(int id) { return new ComponentDefinition(id); }
    public ComponentDefinition setPlugin(ComponentPlugin plugin) {
        W.emit("setPlugin", id);
        W.componentPlugins.put(id, plugin);
        return this;
    }
}
