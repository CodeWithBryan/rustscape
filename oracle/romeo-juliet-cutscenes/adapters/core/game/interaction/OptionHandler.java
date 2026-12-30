package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
/** Adapter: the abstract members RomeoQuestPlugin overrides. */
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
