package oracle;

import core.game.dialogue.DialogueFile;
import core.game.dialogue.Topic;
import core.game.event.EventHook;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports): "rolls" (RandomFunction draws), "kints" (Kotlin Random.Default draws), "names"
 * (item names by id), "npcNames" and "store" (the "daily-jobs-tracking" archive). It is also the player's dialogue
 * interpreter: the open file, the active topics and DialogueInterpreter.handle's routing.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    private static int rolled, krolled;
    /** The listeners' handlers by interaction type. */
    public static final Map<String, Object> handlers = new HashMap<>();
    /** Player.hook's hooks by event class. */
    public static final Map<Class<?>, List<EventHook<?>>> hooks = new HashMap<>();
    public static final List<Topic<?>> activeTopics = new ArrayList<>();
    public static DialogueFile file;
    public static JSONObject store;

    /** The archive: a JSONObject whose puts are recorded. */
    @SuppressWarnings("unchecked")
    static final class Store extends JSONObject {
        @Override
        public Object put(Object key, Object value) {
            emit("storePut", key, value);
            return super.put(key, value);
        }
    }

    @SuppressWarnings("unchecked")
    public static void reset(JSONObject s) {
        state = s;
        rolled = 0;
        krolled = 0;
        handlers.clear();
        hooks.clear();
        activeTopics.clear();
        file = null;
        store = new Store();
        JSONObject initial = (JSONObject) s.get("store");
        if (initial != null) for (Object e : initial.entrySet()) {
            Map.Entry<Object, Object> v = (Map.Entry<Object, Object>) e;
            store.putAll(java.util.Collections.singletonMap(v.getKey(), v.getValue()));
        }
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        if (trace == null) return;
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(json(a));
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    static Object json(Object a) {
        if (a instanceof List) {
            JSONArray list = new JSONArray();
            for (Object o : (List<?>) a) list.add(json(o));
            return list;
        }
        return a;
    }

    public static String repr(Object value) {
        if (value == null) return "null";
        if (value instanceof Integer) return "int:" + value;
        return value.getClass().getSimpleName();
    }

    private static int draw(String key, String event, int bound, int index) {
        Object v = state.get(key);
        JSONArray rolls = v == null ? new JSONArray() : (JSONArray) v;
        int r = index < rolls.size() ? ((Number) rolls.get(index)).intValue() : 0;
        emit(event, bound, r);
        return r;
    }
    public static int random(int bound) { return draw("rolls", "random", bound, rolled++); }
    public static int kint(int bound) { return draw("kints", "krandom", bound, krolled++); }

    private static String name(String key, int id) {
        Object names = state.get(key);
        Object v = names == null ? null : ((JSONObject) names).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    public static String itemName(int id) { return name("names", id); }
    public static String npcName(int id) { return name("npcNames", id); }

    /** DialogueInterpreter.close() as openDialogue calls it. */
    public static void close() {
        if (file != null) emit("close");
        file = null;
        activeTopics.clear();
    }

    /** DialogueInterpreter.open(file, npc): EmptyPlugin.open (the NPC, loadFile, then handle(0, 0)). */
    public static void open(Player player, DialogueFile f, NPC npc) {
        f.setPlayer(player);
        f.setNpc(npc);
        file = f;
        handle(0, 0);
    }

    /** DialogueInterpreter.handle(componentId, buttonId) over the open file. */
    public static Object handle(int c, int b) {
        if (file == null) return "none";
        if (file.getStage() == 1000000) {
            emit("close");
            file = null;
            activeTopics.clear();
            return null;
        }
        if (!activeTopics.isEmpty() && b >= 2) {
            Topic<?> t = activeTopics.get(b - 2);
            if (!t.getSkipPlayer()) emit("player", t.getExpr().name(), java.util.Collections.singletonList(t.getText()));
            if (t.getToStage() instanceof DialogueFile) throw new IllegalStateException("a file topic");
            else if (t.getToStage() instanceof Integer) file.setStage((Integer) t.getToStage());
            activeTopics.clear();
            if (t.getSkipPlayer()) return handle(c, b);
            return null;
        }
        file.handle(c, b - 1);
        return null;
    }
}
