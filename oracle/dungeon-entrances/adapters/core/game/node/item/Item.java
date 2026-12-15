package core.game.node.item;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: an item's id and amount. */
public class Item extends Node {
    private final int id;
    private final int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    @Override public Location getLocation() { return null; }
}
