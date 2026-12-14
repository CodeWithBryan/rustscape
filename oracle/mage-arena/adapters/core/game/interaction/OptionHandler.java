package core.game.interaction;

import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.plugin.Plugin;

/** Adapter: the OptionHandler members MageArenaPlugin overrides. */
public abstract class OptionHandler implements Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    public boolean isWalk() { return true; }
    public boolean isWalk(Player player, Node node) { return isWalk(); }
    public Location getDestination(Node node, Node n) { return null; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
