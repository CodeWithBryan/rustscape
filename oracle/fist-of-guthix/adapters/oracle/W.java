package oracle;

import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports): the players, "names" and "examines" (item definitions by id), "space"
 * (Container.hasSpaceFor's answer) and "allowTokens" (GameWorld.settings.allow_token_purchase).
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** ComponentDefinition plugins by component id. */
    public static final Map<Integer, core.game.component.ComponentPlugin> components = new HashMap<>();
    /** PluginInteractionManager's OBJECT plugins by id. */
    public static final Map<Integer, core.game.interaction.PluginInteraction> objects = new HashMap<>();
    /** DialogueInterpreter's plugins by key. */
    public static final Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();

    public static void reset(JSONObject s) {
        state = s;
        components.clear();
        objects.clear();
        dialogues.clear();
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    public static JSONArray lines(String... lines) {
        JSONArray a = new JSONArray();
        for (String l : lines) a.add(l);
        return a;
    }

    public static String text(String key, int id) {
        Object table = state.get(key);
        Object v = table == null ? null : ((JSONObject) table).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }

    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }
}
