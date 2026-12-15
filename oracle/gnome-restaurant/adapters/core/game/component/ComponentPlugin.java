package core.game.component;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: ComponentPlugin's shape (its open does nothing). */
public abstract class ComponentPlugin implements Plugin<Object> {
    public void open(Player player, Component component) {}
    public abstract boolean handle(Player player, Component component, int opcode, int button, int slot, int itemId);
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
