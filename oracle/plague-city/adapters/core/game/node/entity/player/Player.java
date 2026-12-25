package core.game.node.entity.player;

import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;

/** Adapter: the case's player ("player": location, run). Not a port. */
public class Player extends core.game.node.entity.Entity {
    private final core.game.node.entity.player.link.Settings settings = new core.game.node.entity.player.link.Settings();
    public Player() {
        JSONArray at = (JSONArray) W.get("location");
        location = at == null ? new Location(2514, 9740, 0)
            : new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public core.game.node.entity.player.link.Settings getSettings() { return settings; }
}
