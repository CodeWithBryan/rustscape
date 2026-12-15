package oracle;

import core.game.node.entity.player.Player;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static Player player;
    public static JSONObject state;
    public static JSONArray trace;
    /** The case's injected failure: the recorded call name and which call of it (1 = the first). */
    public static String failName;
    public static long failAt;
    private static final Map<String, Long> counts = new HashMap<>();
    /** The item select's callback and the input dialogue's handler, as stored. */
    public static kotlin.jvm.functions.Function2<Integer, Integer, kotlin.Unit> select;
    public static kotlin.jvm.functions.Function1<Object, kotlin.Unit> input;
    /** The plugin ClassScanner.definePlugin was given. */
    public static Object defined;
    /** The inventory: 28 slots of [id, amount] or null. */
    public static int[][] slots;

    public static void reset() {
        counts.clear();
        select = null;
        input = null;
        defined = null;
    }

    /** Records a call; throws the case's injected failure when it is this one. */
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
        long n = counts.merge(name, 1L, Long::sum);
        if (name.equals(failName) && n == failAt) {
            throw new IllegalStateException("injected " + name);
        }
    }

    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray row = new JSONArray();
        for (Object v : values) row.add(v);
        return row;
    }

    public static int integer(String key) {
        return ((Number) state.get(key)).intValue();
    }
}
