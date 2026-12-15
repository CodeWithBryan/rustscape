package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the inventory's add, recorded, answered by the case (its "addSucceeds"). */
public class Container {
    @SuppressWarnings("unchecked")
    public boolean add(Item... items) {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (Item i : items) ids.add(i.getId());
        W.emit("inventoryAdd", ids);
        return !Boolean.FALSE.equals(W.state.get("addSucceeds"));
    }
    /** remove(item): recorded, answered by the case ("removeSucceeds"). */
    public boolean remove(Item item) {
        W.emit("inventoryRemove", item.getId(), item.getAmount());
        return !Boolean.FALSE.equals(W.state.get("removeSucceeds"));
    }
}
