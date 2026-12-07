package core.game.interaction;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
// The use-with event of the case: the player, the used item and the node it is used with.
public class NodeUsageEvent {
    private final Player player;
    private final Item used;
    private final Node with;
    public NodeUsageEvent(Player player, Item used, Node with) { this.player = player; this.used = used; this.with = with; }
    public Player getPlayer() { return player; }
    public Item getUsedItem() { return used; }
    public Node getUsedWith() { return with; }
}
