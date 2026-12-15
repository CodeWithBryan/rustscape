package oracle;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state, the trace and the objects the driver calls back. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static JSONArray registrations = new JSONArray();
    public static int npcs;
    /** The label the driver gives the next submitted pulse. */
    public static String nextPulse = "?";
    /** Submitted pulses by kind: the player and the pulse. */
    public static final Map<String, Object[]> pulses = new LinkedHashMap<>();
    public static Object forceCallback;
    public static Object dialogue;
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<String, Object> dests = new HashMap<>();
    public static final Map<Integer, Object> ifaceOn = new HashMap<>();
    public static final Map<Integer, Object> ifaceOpen = new HashMap<>();
    public static final Map<Integer, Object> ifaceClose = new HashMap<>();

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

    public static JSONObject player(String name) {
        return (JSONObject) ((JSONObject) state.get("players")).get(name);
    }

    public static JSONObject map(JSONObject p, String key) {
        Object o = p.get(key);
        return o == null ? new JSONObject() : (JSONObject) o;
    }

    public static int level(String name, String kind, int skill) {
        Object o = map(player(name), kind).get(Integer.toString(skill));
        return o == null ? 1 : num(o);
    }

    @SuppressWarnings("unchecked")
    public static int varbit(String name, int id) {
        Object o = map(player(name), "varbits").get(Integer.toString(id));
        return o == null ? 0 : num(o);
    }

    @SuppressWarnings("unchecked")
    public static void setVarbit(String name, int id, int value) {
        JSONObject p = player(name);
        JSONObject v = map(p, "varbits");
        v.put(Integer.toString(id), value);
        p.put("varbits", v);
    }

    public static int ticks() {
        return num(state.get("ticks"));
    }

    @SuppressWarnings("unchecked")
    public static int draw(int bound) {
        JSONArray draws = (JSONArray) state.get("random");
        if (draws.isEmpty()) throw new IllegalStateException("no declared draw");
        Object o = draws.remove(0);
        int value = o instanceof Boolean ? ((Boolean) o ? 1 : 0) : num(o);
        emit("draw", bound, value);
        return value;
    }

    @SuppressWarnings("unchecked")
    public static boolean drawBool() {
        JSONArray draws = (JSONArray) state.get("random");
        if (draws.isEmpty()) throw new IllegalStateException("no declared draw");
        Object o = draws.remove(0);
        boolean value = o instanceof Boolean ? (Boolean) o : num(o) != 0;
        emit("drawBool", value);
        return value;
    }

    public static String key(Location l) {
        return l.getX() + "," + l.getY() + "," + l.getZ();
    }

    /** The declared scenery at a tile, or null. */
    public static Integer scenery(Location l) {
        Object o = ((JSONObject) state.get("scenery")).get(key(l));
        return o == null ? null : num(o);
    }

    @SuppressWarnings("unchecked")
    public static void setScenery(Location l, Integer id) {
        JSONObject s = (JSONObject) state.get("scenery");
        if (id == null) s.remove(key(l));
        else s.put(key(l), id);
    }

    public static boolean timerActive(Entity e) {
        return Boolean.TRUE.equals(player(e.name).get("timer"));
    }

    public static String nextNpc() {
        return "npc" + (npcs++);
    }

    public static boolean isPlayer(Node n) {
        return n instanceof Player;
    }

    public static boolean isNpc(Node n) {
        return n instanceof NPC;
    }

    private W() {}
}
