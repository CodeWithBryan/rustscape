package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;

/** Adapter: the original PluginInteraction's ids and its node handler. */
public abstract class PluginInteraction implements Plugin<Object> {
    int[] ids;
    public boolean handle(Player player, Node node) { return false; }
    public PluginInteraction(int... ids) { this.ids = ids; }
}
