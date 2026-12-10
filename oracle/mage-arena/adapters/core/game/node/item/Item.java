package core.game.node.item;

/** Adapter: an item by id. */
public class Item extends core.game.node.Node {
    public Item(int id) { super(id, null); }
    protected Item(int id, core.game.world.map.Location location) { super(id, location); }
}
