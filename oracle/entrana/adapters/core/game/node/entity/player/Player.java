package core.game.node.entity.player;
import core.game.container.Container;
import oracle.W;
/** Adapter: the inventory, the equipment and the familiar manager of the case. */
public final class Player {
    private final Container inventory = new Container("inventory");
    private final Container equipment = new Container("equipment");
    private final FamiliarManager familiars = new FamiliarManager();
    public Container getInventory() { return inventory; }
    public Container getEquipment() { return equipment; }
    public FamiliarManager getFamiliarManager() { return familiars; }
    public static final class FamiliarManager {
        public boolean hasFamiliar() { W.emit("hasFamiliar"); return W.flag("familiar"); }
        public boolean hasPet() { W.emit("hasPet"); return W.flag("pet"); }
    }
}
