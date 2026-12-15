package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function1;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports): "players", "rolls" (RandomFunction.roll's answers in order), "chance"
 * (getChanceItem's chosen indexes in order, null for none), "durations" (Animation.getDuration by id) and "scenery"
 * (getScenery's ids by "x,y,z").
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The NPCs constructed, in order (their index is their name in the trace). */
    public static final List<core.game.node.entity.npc.NPC> npcs = new ArrayList<>();
    /** The queued scripts by player name. */
    public static final Map<String, Function1<Integer, Boolean>> scripts = new HashMap<>();
    /** The registered handlers: "on" and "dest". */
    public static final Map<String, Object> handlers = new HashMap<>();
    private static int rolls, chances;

    public static void reset(JSONObject s) {
        state = s;
        npcs.clear();
        scripts.clear();
        handlers.clear();
        rolls = 0;
        chances = 0;
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }

    public static boolean roll() {
        JSONArray a = (JSONArray) state.get("rolls");
        if (a == null || rolls >= a.size()) { rolls++; return false; }
        return (Boolean) a.get(rolls++);
    }

    public static Integer chance() {
        JSONArray a = (JSONArray) state.get("chance");
        if (a == null || chances >= a.size()) { chances++; return null; }
        Object v = a.get(chances++);
        return v == null ? null : ((Number) v).intValue();
    }

    public static int duration(int id) {
        Object table = state.get("durations");
        Object v = table == null ? null : ((JSONObject) table).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }

    public static Integer sceneryAt(core.game.world.map.Location l) {
        Object table = state.get("scenery");
        Object v = table == null ? null : ((JSONObject) table).get(l.getX() + "," + l.getY() + "," + l.getZ());
        return v == null ? null : ((Number) v).intValue();
    }

    /** A node's name in the trace: the player's name or "npc#index". */
    public static Object name(Object node) {
        if (node instanceof core.game.node.entity.player.Player) return ((core.game.node.entity.player.Player) node).name;
        if (node instanceof core.game.node.entity.npc.NPC) return "npc#" + npcs.indexOf(node);
        return node == null ? null : node.getClass().getSimpleName();
    }
}
