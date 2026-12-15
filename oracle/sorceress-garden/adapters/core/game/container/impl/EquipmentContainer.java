package core.game.container.impl;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the equipment's amulet slot read (DelMontyDialogue.hasCatAmulet), from the case's "amulet". */
public class EquipmentContainer {
    public static final int SLOT_AMULET = 2;
    private final Player player;
    public EquipmentContainer(Player player) { this.player = player; }
    public Item get(int slot) {
        W.emit("equipment", player.index, slot);
        Object id = W.player(player.index).get("amulet");
        return id == null ? null : new Item(((Number) id).intValue());
    }
}
