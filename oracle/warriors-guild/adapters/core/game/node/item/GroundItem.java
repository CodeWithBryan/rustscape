package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: the item, its location, decay and owner. */
public class GroundItem extends Item {
    final int decay;
    final Player owner;
    public GroundItem(Item item, Location location, int decay, Player owner) {
        super(item.getId(), item.getAmount());
        this.location = location;
        this.decay = decay;
        this.owner = owner;
    }
}
