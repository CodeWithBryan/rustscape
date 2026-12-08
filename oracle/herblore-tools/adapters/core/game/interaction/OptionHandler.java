package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: OptionHandler's abstract handle and its defaults (getValidChildren, which reads scenery definitions, left out). */
public abstract class OptionHandler implements Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    public boolean isDelayed(Player player) { return true; }
    public boolean isWalk(final Player player, final Node node) { return false; }
    public boolean isWalk() { return true; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
