package content.global.skill.summoning.familiar;
import core.game.container.Container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the beast's declared container ("beast"), and a recorded transfer and withdrawAll. */
public class BurdenBeast extends Familiar {
    private final Container container = new Container("beast");
    @Override public boolean isBurdenBeast() { return true; }
    public Container getContainer() { return container; }
    public void withdrawAll() { W.emit("withdrawAll"); }
    public void transfer(Item item, int amount, boolean withdraw) {
        W.emit("transfer", item == null ? null : W.list(item.getId(), item.getAmount()), amount, withdraw);
    }
}
