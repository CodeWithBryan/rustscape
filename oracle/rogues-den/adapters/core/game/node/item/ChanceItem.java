package core.game.node.item;
/** Adapter: the constructor the plugin uses (the minimum amount is the item's amount, as in the original) and the chance rate. */
public class ChanceItem extends Item {
    private final double chanceRate;
    public ChanceItem(int id, int minimumAmount, int maximumAmount, double chanceRate) {
        super(id, minimumAmount);
        this.chanceRate = chanceRate;
    }
    public double getChanceRate() { return chanceRate; }
}
