package core.api;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: hasAnItem over the inventory, the equipment and the active bank (declared maps). */
public final class ContentAPIKt {
    public static ContainerisedItem hasAnItem(Player player, int id) {
        W.emit("hasAnItem", player.getName(), id);
        if (player.getInventory().containItems(id)) return new ContainerisedItem(player.getInventory(), id);
        if (player.getEquipment().containItems(id)) return new ContainerisedItem(player.getEquipment(), id);
        if (player.getBank().containItems(id)) return new ContainerisedItem(player.getBank(), id);
        return new ContainerisedItem(null, -1);
    }
}
