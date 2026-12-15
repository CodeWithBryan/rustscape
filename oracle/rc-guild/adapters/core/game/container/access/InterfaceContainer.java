package core.game.container.access;

import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONArray;

/** Adapter: generateItems recorded (the items' ids and amounts, the options, the interface, child and grid). */
public final class InterfaceContainer {
    @SuppressWarnings("unchecked")
    public static int generateItems(Player player, Item[] itemArray, String[] options, int interfaceIndex, int childIndex, int x, int y) {
        JSONArray items = new JSONArray();
        for (Item i : itemArray) {
            if (i == null) items.add(null);
            else {
                JSONArray a = new JSONArray();
                a.add(i.getId());
                a.add(i.getAmount());
                items.add(a);
            }
        }
        JSONArray opts = new JSONArray();
        for (String o : options) opts.add(o);
        W.emit("generateItems", player.name, items, opts, interfaceIndex, childIndex, x, y);
        return 0;
    }
}
