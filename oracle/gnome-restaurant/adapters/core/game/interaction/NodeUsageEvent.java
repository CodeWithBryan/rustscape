package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** Adapter: the player, the used node and the node it is used with (the original's getters). */
public final class NodeUsageEvent {
    private final Player player;
    private final Node used, with;
    public NodeUsageEvent(Player player, int componentId, Node used, Node with) { this.player = player; this.used = used; this.with = with; }
    public Player getPlayer() { return player; }
    public Node getUsed() { return used; }
    public Node getUsedWith() { return with; }
    public Item getUsedItem() { return (Item) used; }
    public Item getBaseItem() { return (Item) with; }
}
