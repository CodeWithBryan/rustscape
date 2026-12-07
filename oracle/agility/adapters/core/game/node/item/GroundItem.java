package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
// A ground item of the case: its item and location.
public class GroundItem {
    public final Item item;
    public final Location location;
    public GroundItem(Item item, Location location, Player player) { this.item = item; this.location = location; }
}
