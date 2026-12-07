package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: OptionHandler's abstract handle and its default isWalk and getDestination. */
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    public boolean isWalk() { return true; }
    public boolean isWalk(Player player, Node node) { return isWalk(); }
    public Location getDestination(Node node, Node n) { return null; }
}
