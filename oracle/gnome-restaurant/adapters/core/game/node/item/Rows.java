package core.game.node.item;
import java.util.List;
import org.json.simple.JSONArray;
/** Adapter helper: a weighted chance table's rows (id, minimum, maximum, weight) for the trace. */
public final class Rows {
    @SuppressWarnings("unchecked")
    public static JSONArray of(List<WeightedChanceItem> table) {
        JSONArray a = new JSONArray();
        for (WeightedChanceItem i : table) {
            JSONArray r = new JSONArray();
            r.add(i.id); r.add(i.minimum_amount); r.add(i.maximum_amount); r.add(i.weight);
            a.add(r);
        }
        return a;
    }
    public static int id(WeightedChanceItem i) { return i.id; }
}
