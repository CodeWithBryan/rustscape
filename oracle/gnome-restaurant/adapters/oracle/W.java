package oracle;

import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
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
    /** The option and use handlers by "item:id:key" and "use:id:type". */
    public static final Map<String, Object> options = new HashMap<>();
    /** The component plugins by id (ComponentDefinition.put). */
    public static final Map<Integer, Object> components = new HashMap<>();
    /** The interpreter's dialogue plugins by key (DialogueInterpreter.PLUGINS). */
    public static final Map<Integer, DialoguePlugin> registry = new HashMap<>();
    /** The dialogue each player has open. */
    public static final Map<Integer, DialoguePlugin> dialogues = new HashMap<>();
    /** Each player's attributes (GameAttributes' map, "/save:" stripped). */
    public static final List<Map<String, Object>> attributes = new ArrayList<>();
    private static int drawn, kdrawn, tipped;

    public static void reset(JSONObject declared) {
        state = declared;
        pulses.clear();
        players.clear();
        options.clear();
        components.clear();
        registry.clear();
        dialogues.clear();
        attributes.clear();
        drawn = 0;
        kdrawn = 0;
        tipped = 0;
        JSONArray declaredPlayers = (JSONArray) state.get("players");
        for (int i = 0; i < declaredPlayers.size(); i++) {
            players.add(new Player(i));
            Map<String, Object> map = new HashMap<>();
            JSONObject a = (JSONObject) player(i).get("attributes");
            if (a != null) for (Object k : a.keySet()) map.put((String) k, value(a.get(k)));
            attributes.add(map);
        }
    }
    /** A declared attribute value: a number is an Integer, ["item", id, amount] an Item. */
    public static Object value(Object v) {
        if (v instanceof Number) return ((Number) v).intValue();
        if (v instanceof JSONArray) {
            JSONArray a = (JSONArray) v;
            return new Item(((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
        }
        return v;
    }
    /** An attribute value as the trace writes it. */
    @SuppressWarnings("unchecked")
    public static Object json(Object v) {
        if (v == null || v instanceof Integer || v instanceof Boolean || v instanceof String) return v;
        if (v instanceof Item) {
            JSONArray a = new JSONArray();
            a.add("item"); a.add(((Item) v).getId()); a.add(((Item) v).getAmount());
            return a;
        }
        return v.getClass().getName();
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
    /** Kotlin's Array.random(): the next of the case's "kdraws", recorded with the size. */
    public static int kotlinRandom(int size) {
        emit("kotlinRandom", size);
        return ((Number) ((JSONArray) state.get("kdraws")).get(kdrawn++)).intValue();
    }
    /** The next declared tip row (its item id). */
    public static int tip() { return ((Number) ((JSONArray) state.get("tips")).get(tipped++)).intValue(); }
    /** System.currentTimeMillis(): the case's "now". */
    public static long now() {
        emit("now");
        return ((Number) state.get("now")).longValue();
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static JSONObject player(int index) { return (JSONObject) ((JSONArray) state.get("players")).get(index); }
    public static int number(JSONObject o, String key) { return ((Number) o.get(key)).intValue(); }
    public static String name(String map, int id) {
        JSONObject m = (JSONObject) state.get(map);
        Object v = m == null ? null : m.get(String.valueOf(id));
        return v == null ? "null" : (String) v;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray items(Item... items) {
        JSONArray a = new JSONArray();
        for (Item i : items) {
            JSONArray r = new JSONArray();
            r.add(i.getId()); r.add(i.getAmount());
            a.add(r);
        }
        return a;
    }
}
