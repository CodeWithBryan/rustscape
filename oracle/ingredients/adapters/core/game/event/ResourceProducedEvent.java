package core.game.event;
import core.game.node.Node;
/** Adapter: the event's fields as constructed. */
public final class ResourceProducedEvent {
    public final int itemId, amount, original;
    public final Node source;
    public ResourceProducedEvent(int itemId, int amount, Node source, int original) {
        this.itemId = itemId; this.amount = amount; this.source = source; this.original = original;
    }
}
