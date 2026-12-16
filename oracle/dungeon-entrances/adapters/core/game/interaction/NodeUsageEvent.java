package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** Adapter: the event's player and nodes, as the original keeps them. */
public final class NodeUsageEvent {
    private final Player player;
    private final Node used;
    private final Node with;
    public NodeUsageEvent(Player player, int componentId, Node used, Node with) { this.player = player; this.used = used; this.with = with; }
    public Item getUsedItem() { return used instanceof Item ? (Item) used : null; }
    public Item getBaseItem() { return with instanceof Item ? (Item) with : null; }
    public Player getPlayer() { return player; }
    public Node getUsed() { return used; }
    public Node getUsedWith() { return with; }
}
