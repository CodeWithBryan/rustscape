package content.global.skill.summoning.familiar;
import core.game.node.entity.player.Player;
import oracle.W;
// BurdenBeast(owner, id, ticks, pouchId, specialCost, containerSize[, attackStyle]): records the container size after the base.
public abstract class BurdenBeast extends Familiar {
    // The beast's own container: its members record events on the familiar's key ("burden_amount", "burden_remove").
    protected final core.game.container.Container container = new core.game.container.Container("f", "burden");
    public boolean isAllowed(Player owner, core.game.node.item.Item item) { W.emit("burden_is_allowed", owner.key, item.getId(), item.getAmount()); return W.flag("allowed"); }
    public void openInterface() { throw new UnsupportedOperationException(); }
    public BurdenBeast(Player owner, int id, int ticks, int pouchId, int specialCost, int containerSize) {
        super(owner, id, ticks, pouchId, specialCost);
        if (owner != null) W.emit("burden", containerSize);
    }
    public BurdenBeast(Player owner, int id, int ticks, int pouchId, int specialCost, int containerSize, int attackStyle) {
        super(owner, id, ticks, pouchId, specialCost, attackStyle);
        if (owner != null) W.emit("burden", containerSize);
    }
}
