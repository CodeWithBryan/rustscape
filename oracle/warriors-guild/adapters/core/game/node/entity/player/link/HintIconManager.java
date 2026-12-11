package core.game.node.entity.player.link;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: registration and clear recorded. */
public final class HintIconManager {
    private final Player player;
    public HintIconManager(Player player) { this.player = player; }
    public static int registerHintIcon(Player player, Node target) { W.emit("hintIcon", (long) player.idx, W.entity(target)); return 0; }
    public void clear() { W.emit("clearHints", (long) player.idx); }
}
