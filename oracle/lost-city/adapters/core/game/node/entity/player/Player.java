package core.game.node.entity.player;

import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;

/** Adapter: the case's player ("player": location, teleblocked, crafting, active). Not a port. */
public class Player extends core.game.node.entity.Entity {
    private final Skills skills = new Skills();
    public Player() {
        JSONArray at = (JSONArray) W.get("location");
        location = at == null ? new Location(2453, 4474, 0)
            : new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        Object a = W.get("active");
        active = a == null || (Boolean) a;
    }
    @Override public Location getLocation() { W.emit("location", "player"); return location; }
    public Skills getSkills() { return skills; }
    public boolean isTeleBlocked() { W.emit("isTeleBlocked", "player"); return W.flag("teleblocked"); }
}
