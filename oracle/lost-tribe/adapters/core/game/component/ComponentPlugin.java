package core.game.component;

/** Adapter: ComponentPlugin's members (open does nothing, as the original's). Not a port. */
public abstract class ComponentPlugin implements core.plugin.Plugin<Object> {
    public abstract boolean handle(core.game.node.entity.player.Player player, Component component, int opcode, int button, int slot, int itemId);
    public void open(core.game.node.entity.player.Player player, Component component) {}
    public Object fireEvent(String identifier, Object... args) { return null; }
}
