package core.tools;
import core.game.node.item.Item;
import core.game.node.item.Rows;
import core.game.node.item.WeightedChanceItem;
import java.util.List;
import oracle.W;
/**
 * Adapter: RANDOM's nextInt recorded and answered from the case's declared draws; random(a, b) and random(max) are
 * the original's bodies over it. rollWeightedChanceTable records the table's rows and answers the case's next
 * declared row (by item id) with its getItem() (its random(sum) and Collections.shuffle are the live world's, not
 * reproduced here). Not a port.
 */
public final class RandomFunction {
    public static final java.util.Random RANDOM = new java.util.Random() {
        @Override public int nextInt(int bound) { W.emit("nextInt", bound); return W.draw().intValue(); }
    };
    public static final int random(int a, int b) {
        final int n = Math.abs(b - a);
        return Math.min(a, b) + (n == 0 ? 0 : random(n));
    }
    public static final int random(int maxValue) {
        if (maxValue <= 0) {
            return 0;
        }
        return RANDOM.nextInt(maxValue);
    }
    public static Item rollWeightedChanceTable(List<WeightedChanceItem> table) {
        W.emit("rollWeightedChanceTable", Rows.of(table));
        int id = W.tip();
        for (WeightedChanceItem item : table) {
            if (Rows.id(item) == id) return item.getItem();
        }
        throw new IllegalStateException("no row " + id);
    }
}
