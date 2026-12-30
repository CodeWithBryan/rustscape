package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
/** Adapter: the members GoblinDiplomacyPlugin overrides. */
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    public boolean isWalk() { return true; }
    public boolean isWalk(Player player, Node node) { return isWalk(); }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
