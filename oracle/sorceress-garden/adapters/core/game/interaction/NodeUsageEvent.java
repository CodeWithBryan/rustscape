package core.game.interaction;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** Adapter: the player, the used item and the item it is used with. */
public final class NodeUsageEvent {
    private final Player player;
    private final Item used, with;
    public NodeUsageEvent(Player player, Item used, Item with) { this.player = player; this.used = used; this.with = with; }
    public Player getPlayer() { return player; }
    public Item getUsedItem() { return used; }
    public Item getBaseItem() { return with; }
}
