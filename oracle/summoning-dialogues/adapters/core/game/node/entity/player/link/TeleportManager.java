package core.game.node.entity.player.link;
import core.game.world.map.Location;
import oracle.W;
public final class TeleportManager {
    public enum TeleportType { NORMAL, ANCIENT, LUNAR, TELETABS, INSTANT }
    public boolean send(Location location, TeleportType type) { W.emit("teleport", location.list(), type.name()); return true; }
}
