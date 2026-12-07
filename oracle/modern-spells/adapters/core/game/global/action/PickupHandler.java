package core.game.global.action;
import core.game.node.entity.player.Player;
import core.game.node.item.GroundItem;
import oracle.W;
/** Adapter: canTake is recorded and answered by the case ("canTake"; the pickup oracle covers its body). */
public final class PickupHandler {
    public static boolean canTake(Player player, GroundItem item, int type) { W.emit("canTake", item.getId(), type); return W.state.get("canTake") == null || W.flag("canTake"); }
}
