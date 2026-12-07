package content.global.skill.smithing.smelting;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
/** Adapter: the pulse superheat runs (the smelting library is ported and tested on its own); its construction is recorded by run. */
public final class SmeltingPulse extends Pulse {
    private final String text;
    public SmeltingPulse(Player player, Item node, Bar bar, int amount, boolean heat) { text = "SmeltingPulse " + node.getId() + " " + bar.name() + " " + amount + " " + heat; }
    @Override public boolean pulse() { return true; }
    @Override public String toString() { return text; }
}
