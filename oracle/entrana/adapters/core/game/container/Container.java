package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: a declared array of item ids or nulls; toArray is recorded. */
public final class Container {
    private final String name;
    public Container(String name) { this.name = name; }
    public Item[] toArray() {
        W.emit("toArray", name);
        return W.items(name);
    }
}
