package oracle;

import core.game.node.entity.Entity;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state, the trace and the objects the driver calls back. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static JSONArray registrations = new JSONArray();
    public static Object input;
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<Integer, Object> ifaceOn = new HashMap<>();
    /** Submitted pulses, in submission order (null once finished). */
    public static final List<core.game.system.task.Pulse> pulses = new ArrayList<>();
    /** The NPCs the case declared, by label. */
    public static final Map<String, core.game.node.entity.npc.NPC> npcs = new HashMap<>();
    public static final Map<String, core.game.node.entity.player.Player> players = new HashMap<>();
    /** The dialogue file opened last. */
    public static Object dialogue;
    private static int draw;
    /** The label the next NPC constructed takes. */
    public static String nextLabel = "template";

    @SuppressWarnings("unchecked")
    public static void emit(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        trace.add(a);
    }

    @SuppressWarnings("unchecked")
    public static void register(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        registrations.add(a);
    }

    public static String label(Entity e) {
        return e == null ? null : e.name;
    }

    @SuppressWarnings("unchecked")
    public static JSONArray loc(Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }

    public static Location toLoc(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(num(a.get(0)), num(a.get(1)), num(a.get(2)));
    }

    public static int num(Object o) {
        return ((Number) o).intValue();
    }

    public static JSONObject map(JSONObject p, String key) {
        Object o = p.get(key);
        if (o == null) {
            o = new JSONObject();
            p.put(key, o);
        }
        return (JSONObject) o;
    }

    @SuppressWarnings("unchecked")
    public static JSONObject entity(Entity e) {
        boolean player = e instanceof core.game.node.entity.player.Player;
        return map(map(state, player ? "players" : "npcs"), e.name);
    }

    public static boolean flag(Entity e, String key) {
        Object o = entity(e).get(key);
        return o != null && (Boolean) o;
    }

    /** RandomFunction.random(n)'s draw: the next declared value. */
    public static int draw(int bound) {
        JSONArray draws = (JSONArray) state.get("draws");
        if (draws == null || draw >= draws.size()) throw new IllegalStateException("no declared draw");
        int v = num(draws.get(draw++));
        emit("draw", bound, v);
        return v;
    }

    public static String key(int x, int y, int z) {
        return x + "," + y + "," + z;
    }

    /** The field's current scenery at a tile, or null. */
    public static Integer scenery(int x, int y, int z) {
        Object o = map(state, "field").get(key(x, y, z));
        return o == null ? null : num(o);
    }

    @SuppressWarnings("unchecked")
    public static void setScenery(int x, int y, int z, int id) {
        map(state, "field").put(key(x, y, z), id);
    }

    public static Integer statScenery(int x, int y, int z) {
        Object o = map(state, "statics").get(key(x, y, z));
        return o == null ? null : num(o);
    }

    public static String name(int id) {
        Object o = map(state, "names").get(Integer.toString(id));
        if (o == null) throw new IllegalStateException("no declared name for " + id);
        return (String) o;
    }

    @SuppressWarnings("unchecked")
    public static List<String> local(String key) {
        Object o = map(state, "local").get(key);
        List<String> out = new ArrayList<>();
        if (o != null) for (Object x : (JSONArray) o) out.add((String) x);
        return out;
    }

    private W() {}
}
