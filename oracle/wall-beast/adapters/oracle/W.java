package oracle;

import core.game.node.entity.Entity;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function1;
import org.json.simple.JSONArray;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONArray trace;
    public static JSONArray kints;
    public static final Map<String, Entity> nodes = new LinkedHashMap<>();
    /** The queued lambdas, in queue order, with the entity each was queued on. */
    public static final List<Object[]> queued = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    /** A declared Kotlin Random.Default draw in [from, until). */
    public static int kint(int from, int until) {
        emit("krandom", from, until);
        if (kints.isEmpty()) throw new IllegalStateException("no draw left");
        int v = ((Number) kints.remove(0)).intValue();
        if (v < from || v >= until) throw new IllegalStateException("draw " + v + " outside its range");
        return v;
    }

    public static String key(Entity e) {
        return e == null ? null : e.key;
    }

    public static void queue(Entity e, Function1<Integer, Boolean> script) {
        queued.add(new Object[] {e, script});
    }
}
