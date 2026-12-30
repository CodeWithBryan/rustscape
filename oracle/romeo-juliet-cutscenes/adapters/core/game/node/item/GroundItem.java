package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: the item, location and dropper. */
public final class GroundItem extends Item {
    public final Location location;
    public final Player dropper;
    public GroundItem(Item item, Location location, Player player) { super(item.getId(), item.getAmount()); this.location = location; this.dropper = player; }
}
