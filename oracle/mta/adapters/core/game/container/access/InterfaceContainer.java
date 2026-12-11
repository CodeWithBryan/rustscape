package core.game.container.access;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
import org.json.simple.JSONArray;
public final class InterfaceContainer {
    @SuppressWarnings("unchecked")
    public static int generateItems(Player player, Item[] items, String[] options, int iface, int child, int x, int y) {
        JSONArray list = new JSONArray();
        for (Item i : items) list.add(i == null ? null : W.list(i.getId(), i.getAmount()));
        W.emit("generateItems", player.getName(), list, W.list((Object[]) options), iface, child, x, y);
        return 0;
    }
}
