package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
/** Adapter. */
public final class NodeUsageEvent {
    private final Player player; private final Node used; private final Node with;
    public NodeUsageEvent(Player player, Node used, Node with) { this.player = player; this.used = used; this.with = with; }
    public Player getPlayer() { return player; }
    public Node getUsed() { return used; }
    public core.game.node.item.Item getUsedItem() { return (core.game.node.item.Item) used; }
    public Node getUsedWith() { return with; }
}
