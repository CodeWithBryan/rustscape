package oracle;

import core.game.dialogue.DialoguePlugin;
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
    /** The case's players, by index. */
    public static final List<Player> players = new ArrayList<>();
    /** The listener handlers by "id:type:option". */
    public static final Map<String, kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean>> handlers = new HashMap<>();
    /** The option and use handlers by "scenery:id:key", "npc:id:key" and "use:id:type". */
    public static final Map<String, Object> options = new HashMap<>();
    /** The interpreter's dialogue plugins by key (DialogueInterpreter.PLUGINS). */
    public static final Map<Integer, DialoguePlugin> registry = new HashMap<>();
    /** The dialogue each player has open. */
    public static final Map<Integer, DialoguePlugin> dialogues = new HashMap<>();
    private static int drawn;

    public static void reset(JSONObject declared) {
        state = declared;
        pulses.clear();
        players.clear();
        handlers.clear();
        options.clear();
        registry.clear();
        dialogues.clear();
        drawn = 0;
        JSONArray declaredPlayers = (JSONArray) state.get("players");
        for (int i = 0; i < declaredPlayers.size(); i++) players.add(new Player(i));
    }
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** The next declared draw (a case declares every draw it makes). */
    public static Number draw() { return (Number) ((JSONArray) state.get("draws")).get(drawn++); }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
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
        JSONArray a = (JSONArray) value;
        return Location.create(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    /** An integer entry of a declared map inside an object (string keys), or the fallback. */
    public static int lookupIn(JSONObject o, String map, Object key, int fallback) {
        JSONObject m = (JSONObject) o.get(map);
        Object v = m == null ? null : m.get(String.valueOf(key));
        return v == null ? fallback : ((Number) v).intValue();
    }
}
