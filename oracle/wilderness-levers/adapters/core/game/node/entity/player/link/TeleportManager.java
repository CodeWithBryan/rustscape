package core.game.node.entity.player.link;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: records send; the constant and the type names are the original's. */
public final class TeleportManager {
    public static final int WILDY_TELEPORT = 1 << 16 | 8;
    public enum TeleportType { NORMAL, ANCIENT, LUNAR, TELETABS, INSTANT }
    public boolean send(Location location, TeleportType type) { return send(location, type, 0); }
    public boolean send(Location location, TeleportType type, int teleportType) {
        W.emit("teleport", W.tile(location), type.name(), teleportType);
        return true;
    }
}
