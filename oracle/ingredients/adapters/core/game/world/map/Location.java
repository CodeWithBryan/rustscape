package core.game.world.map;
import oracle.W;
/** Adapter: the player's location; its region id answers from declared case state. */
public final class Location {
    public static Location ofPlayer() { return new Location(); }
    public int getRegionId() {
        W.emit("regionId");
        return W.number("region");
    }
}
