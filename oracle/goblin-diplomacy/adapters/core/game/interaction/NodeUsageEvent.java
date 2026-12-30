package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** Adapter: the player, the used node and the node used with (the original's getters). */
public final class NodeUsageEvent {
    private final Player player;
    private final Node used, with;
    public NodeUsageEvent(Player player, Node used, Node with) { this.player = player; this.used = used; this.with = with; }
    public Item getBaseItem() { return with instanceof Item ? (Item) with : null; }
    public Item getUsedItem() { return used instanceof Item ? (Item) used : null; }
    public Player getPlayer() { return player; }
}
