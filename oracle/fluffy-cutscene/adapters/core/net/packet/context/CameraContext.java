package core.net.packet.context;
import core.game.node.entity.player.Player;
/** Adapter: the values the camera packet writes. */
public final class CameraContext {
    public enum CameraType { POSITION, ROTATION, SET, RESET, SHAKE }
    public final CameraType type;
    public final int x, y, height, speed, zoomSpeed;
    public CameraContext(Player player, CameraType type, int x, int y, int height, int speed, int zoomSpeed) {
        this.type = type; this.x = x; this.y = y; this.height = height; this.speed = speed; this.zoomSpeed = zoomSpeed;
    }
}
