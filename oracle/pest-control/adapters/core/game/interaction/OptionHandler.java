package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;

/** Adapter: the option handler's handle member. */
public abstract class OptionHandler implements Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
}
