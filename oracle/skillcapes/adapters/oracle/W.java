package oracle;

import core.game.node.Node;
import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.List;
import kotlin.jvm.functions.Function2;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static int[] equipIds, unequipIds;
    public static Function2<Player, Node, Boolean> equip, unequip;
    /** The ids ItemDefinition.forId was asked for, in order. */
    public static final List<Integer> operateIds = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
}
