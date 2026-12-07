package core.game.node.entity.player.link;
import core.game.node.Node;
import core.game.node.entity.player.Player;
// registerHeightHintIcon and removeHintIcon are recorded; a registration answers the case's "icon" (else 0).
public final class HintIconManager {
    public static int registerHeightHintIcon(Player player, Node target, int height) {
        oracle.W.emit("hint_icon", oracle.W.label(target), height);
        return oracle.W.state.containsKey("icon") ? oracle.W.number("icon") : 0;
    }
    public static void removeHintIcon(Player player, int slot) { oracle.W.emit("remove_hint_icon", slot); }
}
