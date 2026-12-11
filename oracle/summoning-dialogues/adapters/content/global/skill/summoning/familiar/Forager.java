package content.global.skill.summoning.familiar;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
/** A forager: only its constructor and getRandom are reached. */
public class Forager extends BurdenBeast {
    public Forager(Player owner, int id, int ticks, int pouchId, int specialCost, final Item... items) { super(owner, id); }
    public int getRandom() { return 0; }
}
