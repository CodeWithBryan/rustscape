package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
/** Adapter: the handler's entry point. */
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
}
