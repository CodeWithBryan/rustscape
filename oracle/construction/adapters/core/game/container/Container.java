package core.game.container;

import core.game.node.item.Item;

/** Adapter: the inventory members construction names; this corpus has no inventory. */
public class Container {
    public boolean contains(int id, int amount) { throw oracle.W.unreached("Container.contains"); }
    public boolean containsItem(Item item) { throw oracle.W.unreached("Container.containsItem"); }
    public boolean remove(Item... items) { throw oracle.W.unreached("Container.remove"); }
    public Item getItem(Item item) { throw oracle.W.unreached("Container.getItem"); }
    public Item replace(Item item, int slot) { throw oracle.W.unreached("Container.replace"); }
}
