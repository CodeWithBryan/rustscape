package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case (one class loader per case, so every
 * static of the original starts fresh). Answers come from the case's
 * declared state; they are service inputs, not ports of the original
 * subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a instanceof String[] ? list((String[]) a) : a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object[] values) {
        JSONArray out = new JSONArray();
        for (Object v : values) out.add(v);
        return out;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray ints(int... values) {
        JSONArray out = new JSONArray();
        for (int v : values) out.add(v);
        return out;
    }
    public static int number(String key, int fallback) {
        Object v = state.get(key);
        return v == null ? fallback : ((Number) v).intValue();
    }
    /** The next declared draw of a queue; a missing one fails the case. */
    public static int draw(String queue) {
        JSONArray q = (JSONArray) ((JSONObject) state.get("draws")).get(queue);
        if (q == null || q.isEmpty()) throw new IllegalStateException("no " + queue + " draw declared");
        return ((Number) q.remove(0)).intValue();
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    /** An entity in a trace: a player's index, or ["npc", serial]. */
    public static Object entity(Object e) {
        if (e == null) return null;
        if (e instanceof core.game.node.entity.player.Player) return (long) ((core.game.node.entity.player.Player) e).idx;
        if (e instanceof core.game.node.entity.npc.NPC) return list(new Object[] { "npc", (long) ((core.game.node.entity.npc.NPC) e).serial });
        throw new IllegalArgumentException(e.getClass().getName());
    }
    /** A dialogue argument or attribute value in a trace. */
    public static Object value(Object v) {
        if (v == null || v instanceof Boolean || v instanceof String) return v;
        if (v instanceof Integer) return (long) (Integer) v;
        if (v instanceof core.game.node.entity.Entity) return entity(v);
        if (v instanceof core.game.node.scenery.Scenery) return ((core.game.node.scenery.Scenery) v).json();
        if (v instanceof Enum) return "enum:" + ((Enum<?>) v).ordinal();
        throw new IllegalArgumentException(v.getClass().getName());
    }
}
