package core.tools;

import core.game.node.item.Item;
import core.game.node.item.WeightedChanceItem;
import java.util.List;
import oracle.W;

/**
 * Adapter: RandomFunction.random(int) and random(double, double) are the case's declared draws (recorded with their
 * bounds); roll and random(int, int) are the original's bodies, spliced in by the generator, over that draw;
 * rollWeightedChanceTable answers the declared row (by item id) and takes its getItem() (its random(sum) and
 * Collections.shuffle are not reproduced). Not a port.
 */
public final class RandomFunction {
    public static final int random(int maxValue) { return W.random(maxValue); }
    public static final double random(double a, double b) { return W.randomDouble(a, b); }
    /* ROLL */
    /* RANDOM_RANGE */
    public static Item rollWeightedChanceTable(List<WeightedChanceItem> table) {
        int id = W.table(table.size());
        for (WeightedChanceItem item : table) {
            Item it = item.getItem();
            if (it.getId() == id) return it;
        }
        throw new IllegalStateException("no row " + id);
    }
}
