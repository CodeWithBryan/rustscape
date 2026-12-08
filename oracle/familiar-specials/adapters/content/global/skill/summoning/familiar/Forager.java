package content.global.skill.summoning.familiar;
import core.game.node.entity.combat.equipment.WeaponInterface;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.tools.RandomFunction;
import oracle.W;
// Forager (world/familiars has its own corpus): the constructors pass the original's arguments and record the items;
// produceItem(item) records one event and answers from the case; produceItem(), handlePassiveAction() and getRandom()
// are the original's bodies.
public abstract class Forager extends BurdenBeast {
    private final Item[] items;
    public Forager(Player owner, int id, int ticks, int pouchId, int specialCost, int attackStyle, final Item... items) {
        super(owner, id, ticks, pouchId, specialCost, 30, attackStyle);
        this.items = items;
        if (owner != null) {
            Object[] list = new Object[items.length];
            for (int i = 0; i < items.length; i++) list[i] = W.list(items[i].getId(), items[i].getAmount());
            W.emit("forager", W.list(list));
        }
    }
    public Forager(Player owner, int id, int ticks, int pouchId, int specialCost, final Item... items) {
        this(owner, id, ticks, pouchId, specialCost, WeaponInterface.STYLE_DEFENSIVE, items);
    }
    public boolean produceItem(final Item item) {
        W.emit("forager_produce", item.getId(), item.getAmount());
        return W.flag("produce");
    }
    public boolean produceItem() {
        if (items == null || items.length == 0) {
            return false;
        }
        return produceItem(items[RandomFunction.random(items.length)]);
    }
    public void handlePassiveAction() {
    }
    public int getRandom() {
        return 11;
    }
}
