package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
// The option handler base the familiar classes' configureFamiliar plugins extend.
public abstract class OptionHandler implements Plugin<Object> {
    public abstract boolean handle(Player player, Node node, String option);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
