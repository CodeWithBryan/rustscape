package core.game.node.entity.player;

import core.game.event.Event;
import core.game.event.EventHook;
import core.game.event.JobAssignmentEvent;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: the case's player ("player": name, artificial, location, inventory, elsewhere (ids held in the bank or
 * the equipment), levels, room (the adds that succeed), attributes). hook keeps the hooks by event class; dispatch
 * records the event. Not a port.
 */
public class Player extends core.game.node.entity.Entity {
    public final String name;
    public boolean artificial;
    public final Map<Integer, Integer> held = new TreeMap<>();
    public final Set<Integer> elsewhere = new HashSet<>();
    public final Map<Integer, Integer> levels = new TreeMap<>();
    public int room;

    @SuppressWarnings("unchecked")
    public Player(JSONObject s) {
        name = (String) s.get("name");
        update(s);
    }

    @SuppressWarnings("unchecked")
    public void update(JSONObject s) {
        if (s.get("artificial") != null) artificial = (Boolean) s.get("artificial");
        JSONArray at = (JSONArray) s.get("location");
        if (at != null) {
            x = ((Number) at.get(0)).intValue();
            y = ((Number) at.get(1)).intValue();
            z = ((Number) at.get(2)).intValue();
        }
        JSONObject inv = (JSONObject) s.get("inventory");
        if (inv != null) {
            held.clear();
            for (Object e : inv.entrySet()) {
                Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
                held.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
            }
        }
        JSONArray other = (JSONArray) s.get("elsewhere");
        if (other != null) {
            elsewhere.clear();
            for (Object o : other) elsewhere.add(((Number) o).intValue());
        }
        JSONObject lv = (JSONObject) s.get("levels");
        if (lv != null) for (Object e : lv.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            levels.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
        if (s.get("room") != null) room = ((Number) s.get("room")).intValue();
        JSONObject attrs = (JSONObject) s.get("attributes");
        if (attrs != null) for (Object e : attrs.entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            Object value = v.getValue();
            attributes.put(v.getKey(), value instanceof Number ? (Object) ((Number) value).intValue() : value);
        }
    }

    public String getUsername() { return name; }
    public boolean isArtificial() { return artificial; }

    public <T extends Event> void hook(Class<T> event, EventHook<T> hook) {
        W.emit("hook", event.getSimpleName());
        W.hooks.computeIfAbsent(event, k -> new java.util.ArrayList<>()).add(hook);
    }

    public void dispatch(Event event) {
        if (event instanceof JobAssignmentEvent) {
            JobAssignmentEvent e = (JobAssignmentEvent) event;
            W.emit("dispatch", "JobAssignmentEvent", e.getJobType().name(), e.getEmployerNpc().getId());
        } else {
            W.emit("dispatch", event.getClass().getSimpleName());
        }
    }
}
