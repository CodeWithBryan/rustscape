package oracle;

import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONArray trace;
    public static JSONArray rolls;
    public static final Map<String, Entity> nodes = new LinkedHashMap<>();
    public static final List<NPC> created = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    /** A declared RandomFunction.roll answer. */
    public static boolean roll() {
        if (rolls.isEmpty()) throw new IllegalStateException("no roll left");
        return (Boolean) rolls.remove(0);
    }

    /** An attribute value as the fixture shows it: an int, "@key" for an entity, a list, or the class. */
    @SuppressWarnings("unchecked")
    public static Object render(Object value) {
        if (value == null) return null;
        if (value instanceof Integer) return value;
        if (value instanceof Entity) return "@" + ((Entity) value).key;
        if (value instanceof List) {
            JSONArray out = new JSONArray();
            for (Object o : (List<?>) value) out.add(render(o));
            return out;
        }
        return value.getClass().getName();
    }
}
