package core.game.node.entity.player;

import core.game.world.map.Location;
import java.util.Map;
import java.util.TreeMap;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: a player of the case ("players": name, location, inventory, int attributes, hatchet, active). Not a port.
 */
public class Player extends core.game.node.entity.Entity {
    public final String name;
    public final Map<Integer, Integer> held = new TreeMap<>();
    public final String hatchet;

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        name = (String) s.get("name");
        JSONArray at = (JSONArray) s.get("location");
        location = at == null ? new Location(2506, 3517, 0)
            : new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
        JSONObject inv = (JSONObject) s.get("inventory");
        if (inv != null) for (Object e : inv.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            held.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
        JSONObject attrs = (JSONObject) s.get("attributes");
        if (attrs != null) for (Object e : attrs.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            attributes.put(v.getKey(), ((Number) v.getValue()).intValue());
        }
        hatchet = (String) s.get("hatchet");
        Object a = s.get("active");
        active = a == null || (Boolean) a;
    }
    public String getUsername() { return name; }
    private final PacketDispatch dispatch = new PacketDispatch();
    public PacketDispatch getPacketDispatch() { return dispatch; }
    public final class PacketDispatch {
        public void sendMessage(String message) { oracle.W.emit("message", name, message); }
    }
}
