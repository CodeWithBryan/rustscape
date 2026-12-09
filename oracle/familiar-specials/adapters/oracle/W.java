package oracle;

import core.game.node.Node;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world of one case: answers come from the case's declared state (service inputs, not ports). */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The pulses submitted to GameWorld's pulser, in order; the driver's "pulse" operation runs the first. */
    public static final List<Pulse> pulses = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray row = new JSONArray();
        for (Object v : values) row.add(v);
        return row;
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static String key(Node node) { return node == null ? null : node.key; }
    public static JSONArray anim(Animation a) { return list(a.id, a.priority.name()); }
    public static JSONArray gfx(Graphics g) { return list(g.id, g.height); }
    /** The case's nodes by key (the owner, the familiar, the target and the declared extra NPCs). */
    public static final java.util.Map<String, Node> nodes = new java.util.HashMap<>();
    /** canCombatSpecial's answer: membership in the case's "combatable" keys when declared, else the flag. */
    public static boolean combatable(Node target) {
        Object v = state.get("combatable");
        if (v == null) return flag("canCombatSpecial");
        return target != null && ((JSONArray) v).contains(target.key);
    }
    /** Skills.getLevel(slot): the case's per-slot "dynamicLevels" when declared. */
    public static int dynamic(int slot, int fallback) {
        Object v = state.get("dynamicLevels");
        return v == null ? fallback : ((Number) ((JSONArray) v).get(slot)).intValue();
    }
    public static boolean flag(String name) { Object v = state.get(name); return v != null && (Boolean) v; }
    public static Location location(String key) {
        Object v = ((JSONObject) state.get("locations")).get(key);
        if (v == null) return null;
        JSONArray l = (JSONArray) v;
        return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    /** Whether the case declares an object on the tile (state "objects"). */
    public static boolean objectAt(Location l) { return objectRow(l) != null; }
    /** The case's first declared object row on the tile, or null. */
    public static JSONArray objectRow(Location l) {
        Object v = state.get("objects");
        if (v == null) return null;
        for (Object o : (JSONArray) v) {
            JSONArray t = (JSONArray) o;
            if (((Number) t.get(0)).intValue() == l.getX() && ((Number) t.get(1)).intValue() == l.getY() && ((Number) t.get(2)).intValue() == l.getZ()) return t;
        }
        return null;
    }
    public static int number(String name, int fallback) { Object v = state.get(name); return v == null ? fallback : ((Number) v).intValue(); }
    public static int walkRadius(String key) { return ((Number) state.get("walkRadius")).intValue(); }
    public static int level(String key, int slot) { return ((Number) state.get("level")).intValue(); }
    /** RandomFunction.random(max) and randomize(max): the case's next declared draw (recorded). */
    public static int draw(String name, int max) {
        emit(name, max);
        JSONArray draws = (JSONArray) state.get("draws");
        return ((Number) draws.remove(0)).intValue();
    }
}
