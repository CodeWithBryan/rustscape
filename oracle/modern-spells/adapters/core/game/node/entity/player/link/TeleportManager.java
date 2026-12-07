package core.game.node.entity.player.link;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: send is recorded and answered by the case (the teleport library is the teleport oracle's). */
public final class TeleportManager {
    public enum TeleportType { NORMAL, ANCIENT, LUNAR, TELETABS, HOME, OBELISK, TELE_OTHER }
    public boolean send(Location location, TeleportType type) { W.emit("teleport", location.json(), type.name()); return W.flag("teleportSent"); }
    public boolean send(Location location, TeleportType type, int audio) { W.emit("teleportAudio", location.json(), type.name(), audio); return W.flag("teleportSent"); }
    public Current getCurrentTeleport() { return new Current(); }
    public static final class Current { public void stop() { W.emit("stopTeleport"); } }
}
