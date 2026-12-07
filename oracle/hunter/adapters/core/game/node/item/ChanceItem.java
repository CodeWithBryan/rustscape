package core.game.node.item;
import core.game.node.entity.npc.drop.DropFrequency;
import core.tools.RandomFunction;
/** Adapter: a chance item's id, amounts and rate; getRandomItem is the pinned body. */
public final class ChanceItem extends Item {
    private final int minimumAmount;
    private final int maximumAmount;
    private final double chanceRate;
    public ChanceItem(int id) { this(id, 1, 1, 1.0); }
    public ChanceItem(int id, int minimumAmount, int maximumAmount, DropFrequency frequency) { this(id, minimumAmount, maximumAmount, (double) DropFrequency.rate(frequency)); }
    private ChanceItem(int id, int minimumAmount, int maximumAmount, double chanceRate) {
        super(id, minimumAmount);
        this.minimumAmount = minimumAmount;
        this.maximumAmount = maximumAmount;
        this.chanceRate = chanceRate;
    }
    public double getChanceRate() { return chanceRate; }
    /* GET_RANDOM_ITEM */
}
