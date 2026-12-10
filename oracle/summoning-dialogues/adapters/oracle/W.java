package oracle;
import core.game.node.Node;
import org.json.simple.JSONArray;
/** The trace of one operation and the case's declared draws. */
public final class W {
    public static JSONArray trace;
    public static JSONArray draws;
    /** RegionManager.getLocalNPCs's answer. */
    public static java.util.List<core.game.node.entity.npc.NPC> local = new java.util.ArrayList<>();
    /** The pulses submitted, in order. */
    public static java.util.List<core.game.system.task.Pulse> pulses = new java.util.ArrayList<>();
    /** GameWorld.getTicks's answer. */
    public static int ticks;
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray out = new JSONArray();
        for (Object v : values) out.add(v);
        return out;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray keys(Object... values) {
        JSONArray out = new JSONArray();
        for (Object v : values) out.add(v instanceof Node ? "@" + ((Node) v).key : String.valueOf(v));
        return out;
    }
    public static int draw() {
        if (draws.isEmpty()) throw new IllegalStateException("no draw left");
        return ((Number) draws.remove(0)).intValue();
    }
}
