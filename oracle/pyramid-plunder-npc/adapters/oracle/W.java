package oracle;

import core.game.world.map.Location;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state and the trace. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();

    @SuppressWarnings("unchecked")
    public static void emit(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        trace.add(a);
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

    /** A player's declared state by tag. */
    public static JSONObject player(String tag) {
        return (JSONObject) ((JSONObject) state.get("players")).get(tag);
    }

    /** A declared flag of the NPC ("npc") or of a player; false when missing. */
    public static boolean flag(String tag, String key) {
        JSONObject o = "npc".equals(tag) ? (JSONObject) state.get("npc") : player(tag);
        return o != null && Boolean.TRUE.equals(o.get(key));
    }

    private W() {}
}
