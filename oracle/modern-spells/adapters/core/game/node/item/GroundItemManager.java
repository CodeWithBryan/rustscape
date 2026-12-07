package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: the case's ground item at a tile ("groundNow": the same item, null, or "ahab"), recorded; destroy is recorded. */
public final class GroundItemManager {
    public static GroundItem get(int id, Location location, Player player) {
        W.emit("groundItem", id, location.json());
        Object now = W.state.get("groundNow");
        if (now == null) return null;
        if ("ahab".equals(now)) return core.game.interaction.SpecialGroundItems.AHAB_BEER.asGroundItem();
        JSONObject g = (JSONObject) now;
        return new GroundItem(((Number) g.get("id")).intValue(), ((Number) g.get("amount")).intValue(), ((Number) g.get("charge")).intValue(), Location.of(g.get("at")));
    }
    public static GroundItem destroy(GroundItem item) { W.emit("destroyGround", item.getId()); return item; }
}
