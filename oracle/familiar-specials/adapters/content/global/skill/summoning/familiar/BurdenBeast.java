package content.global.skill.summoning.familiar;
import core.game.node.entity.player.Player;
import oracle.W;
// BurdenBeast(owner, id, ticks, pouchId, specialCost, containerSize): records the container size after the base.
public abstract class BurdenBeast extends Familiar {
    public BurdenBeast(Player owner, int id, int ticks, int pouchId, int specialCost, int containerSize) {
        super(owner, id, ticks, pouchId, specialCost);
        if (owner != null) W.emit("burden", containerSize);
    }
}
