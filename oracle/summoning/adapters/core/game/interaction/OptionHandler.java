package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the abstract handle. Its walk, delay and destination members are not here. */
public abstract class OptionHandler implements Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    /** isWalk(): the original's default (FamiliarItemOptionPlugin overrides it). */
    public boolean isWalk() { return true; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
