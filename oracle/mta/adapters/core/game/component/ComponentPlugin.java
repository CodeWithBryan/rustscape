package core.game.component;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
public abstract class ComponentPlugin implements Plugin<Object> {
    public abstract boolean handle(Player player, Component component, int opcode, int button, int slot, int itemId);
}
