package core.game.node.entity.player.link;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: registering and removing a hint icon are recorded; the slot is the case's "hintSlot" (default 1). */
public final class HintIconManager {
    public static int registerHintIcon(Player player, Node target) {
        W.emit("hintIcon", W.label(target));
        Object slot = W.state.get("hintSlot");
        return slot == null ? 1 : ((Number) slot).intValue();
    }
    public static void removeHintIcon(Player player, int slot) { W.emit("removeHintIcon", slot); }
}
