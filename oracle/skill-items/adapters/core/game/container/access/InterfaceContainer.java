package core.game.container.access;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** Adapter: generateItems recorded with its items ([id, amount] or null), options, interface, child, x, y and key. */
public class InterfaceContainer {
    public static int generateItems(Player player, Item[] itemArray, String[] options, int interfaceIndex, int childIndex,
                                    int x, int y, int key) {
        org.json.simple.JSONArray items = new org.json.simple.JSONArray();
        for (Item item : itemArray) {
            if (item == null) { items.add(null); continue; }
            org.json.simple.JSONArray a = new org.json.simple.JSONArray();
            a.add(item.getId());
            a.add(item.getAmount());
            items.add(a);
        }
        org.json.simple.JSONArray opts = new org.json.simple.JSONArray();
        for (String o : options) opts.add(o);
        oracle.W.emit("generateItems", items, opts, interfaceIndex, childIndex, x, y, key);
        return key;
    }
}
