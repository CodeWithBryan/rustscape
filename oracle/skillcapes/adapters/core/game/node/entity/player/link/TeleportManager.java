package core.game.node.entity.player.link;
import core.game.world.map.Location;
/** Adapter. */
public final class TeleportManager {
    public enum TeleportType { INSTANT, TELE_OTHER }
    public boolean send(Location location, TeleportType type) { return true; }
}
