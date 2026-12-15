package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the object ids an interaction plugin names and its object handle. */
public abstract class PluginInteraction implements Plugin<Object> {
    public int[] ids;
    public boolean handle(Player player, Node node) { return false; }
    public PluginInteraction(int... ids) { this.ids = ids; }
}
