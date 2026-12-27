package oracle;

import core.game.node.entity.npc.AbstractNPC;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared state; they are service inputs, not
 * ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    /** The pulses the world pulser was given and that have not finished, in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    public static final List<Player> players = new ArrayList<>();
    /** The case's NPCs (the state's "npcs"), by index. */
    public static final List<NPC> npcs = new ArrayList<>();
    /** The use-with handlers by "type:used:with". */
    public static final Map<String, kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean>> handlers = new HashMap<>();
    /** The defineInteraction handlers by "type:id:option". */
    public static final Map<String, kotlin.jvm.functions.Function3<Player, core.game.node.Node, Integer, Boolean>> interactions = new HashMap<>();
    /** The option and use handlers by "scenery:id:key", "npc:id:key" and "use:id:type". */
    public static final Map<String, Object> options = new HashMap<>();
    /** The constructed LumberKittenNPC the kitten ops act on. */
    public static AbstractNPC kitten;
    public static int created, constructed, draws;

    public static void reset(JSONObject declared) {
        state = declared;
        pulses.clear();
        players.clear();
        npcs.clear();
        handlers.clear();
        interactions.clear();
        options.clear();
        kitten = null;
        created = 0;
        constructed = 0;
        draws = 0;
        JSONArray declaredPlayers = (JSONArray) state.get("players");
        for (int i = 0; i < declaredPlayers.size(); i++) players.add(new Player(i));
        JSONArray declaredNpcs = (JSONArray) state.getOrDefault("npcs", new JSONArray());
        for (int i = 0; i < declaredNpcs.size(); i++) {
            JSONObject n = (JSONObject) declaredNpcs.get(i);
            npcs.add(new NPC(i, number(n, "id"), location(n.get("location"))));
        }
    }
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static JSONObject player(int index) { return (JSONObject) ((JSONArray) state.get("players")).get(index); }
    public static int number(JSONObject o, String key) { return ((Number) o.get(key)).intValue(); }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX()); a.add(l.getY()); a.add(l.getZ());
        return a;
    }
    public static Location location(Object value) {
        if (value == null) return null;
        JSONArray a = (JSONArray) value;
        return Location.create(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    /** The world's declared tick (GameWorld.ticks). */
    public static int ticks() { return ((Number) state.getOrDefault("ticks", 0L)).intValue(); }
    /** The case's clock ("now", 1700000000000 when absent). */
    public static long now() { return ((Number) state.getOrDefault("now", 1700000000000L)).longValue(); }
    /** A stored Long as recorded: its offset from the case's clock. */
    public static String stamp(long value) { return "now" + (value - now() >= 0 ? "+" : "") + (value - now()); }
    /** The case's next draw (0 once they run out). */
    public static int draw() {
        JSONArray d = (JSONArray) state.getOrDefault("draws", new JSONArray());
        return draws < d.size() ? ((Number) d.get(draws++)).intValue() : 0;
    }
}
