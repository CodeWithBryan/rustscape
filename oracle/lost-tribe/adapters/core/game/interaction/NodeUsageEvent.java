package core.game.interaction;

/** Adapter: a use-with event (player, used item, target). Not a port. */
public class NodeUsageEvent {
    private final core.game.node.entity.player.Player player; private final core.game.node.item.Item used; private final core.game.node.Node with;
    public NodeUsageEvent(core.game.node.entity.player.Player p, core.game.node.item.Item used, core.game.node.Node with) { player = p; this.used = used; this.with = with; }
    public core.game.node.entity.player.Player getPlayer() { return player; }
    public core.game.node.item.Item getUsedItem() { return used; }
    public core.game.node.Node getUsedWith() { return with; }
}
