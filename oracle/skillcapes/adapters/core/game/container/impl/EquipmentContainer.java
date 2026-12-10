package core.game.container.impl;
import core.game.container.Container;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the cape slot and the bonus refresh. */
public final class EquipmentContainer extends Container {
    public static final int SLOT_CAPE = 1;
    public EquipmentContainer() { super("equipment"); }
    public static void updateBonuses(Player player) { W.emit("updateBonuses"); }
}
