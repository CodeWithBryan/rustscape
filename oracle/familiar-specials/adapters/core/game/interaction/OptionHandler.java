package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
// The option handler base the familiar classes' configureFamiliar plugins extend.
public abstract class OptionHandler implements Plugin<Object> {
    // The last handler defined or set: the driver's "option" runs it.
    public static OptionHandler last;
    public abstract boolean handle(Player player, Node node, String option);
    public Object fireEvent(String identifier, Object... args) { return null; }
}
