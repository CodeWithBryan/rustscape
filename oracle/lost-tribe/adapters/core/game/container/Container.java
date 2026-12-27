package core.game.container;

import oracle.W;

/** Adapter: the player's containers ("inventory", "bank", "equipment"), each call recorded with the container's name. Not a port. */
public class Container {
    final String name;
    public Container(String name) { this.name = name; }
    public boolean containsItem(core.game.node.item.Item i) { W.emit(name + ".containsItem", i.getId(), i.getAmount()); return W.amount(name, i.getId()) >= i.getAmount(); }
    public boolean contains(int id, int amount) { W.emit(name + ".contains", id, amount); return W.amount(name, id) >= amount; }
    public boolean add(core.game.node.item.Item i) { W.emit(name + ".add", i.getId(), i.getAmount()); return W.add(i.getId(), i.getAmount()); }
    public boolean remove(core.game.node.item.Item i) { W.emit(name + ".remove", i.getId(), i.getAmount()); return W.remove(i.getId(), i.getAmount()); }
    public core.game.node.item.Item get(int slot) { W.emit(name + ".get", slot); Integer id = W.equipped(slot); return id == null ? null : new core.game.node.item.Item(id); }
}
