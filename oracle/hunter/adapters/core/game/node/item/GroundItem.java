package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: a ground item with its serial in the case. */
public class GroundItem extends Item {
    public final int serial;
    public GroundItem(Item item, Location location, Player player) {
        super(item.getId(), item.getAmount());
        this.location = location;
        this.serial = oracle.W.nextGround(this);
        oracle.W.emit("newGround", serial, item.getId(), item.getAmount(), oracle.W.loc(location));
    }
}
