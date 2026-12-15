package core.game.node.item;

/** Adapter: ChanceItem(id, min, max, rate) is the Item(id, min) with its rate. Not a port. */
public class ChanceItem extends Item {
    private final double rate;
    public ChanceItem(int id, int minimumAmount, int maximumAmount, double chanceRate) {
        super(id, minimumAmount);
        rate = chanceRate;
    }
    public double getChanceRate() { return rate; }
}
