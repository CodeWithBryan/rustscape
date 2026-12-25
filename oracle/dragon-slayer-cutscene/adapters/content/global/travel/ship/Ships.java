package content.global.travel.ship;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: the one constant DragonSlayerCutscene names, its location (the original's) and a recorded sail (the ships corpus covers its body). */
public enum Ships {
    PORT_SARIM_TO_CRANDOR(Location.create(2849, 3238, 0));
    private final Location location;
    Ships(Location location) { this.location = location; }
    public Location getLocation() { return location; }
    public void sail(Player player) { oracle.W.emit("sail", name()); }
}
