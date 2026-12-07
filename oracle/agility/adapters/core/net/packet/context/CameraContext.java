package core.net.packet.context;
import core.game.node.entity.player.Player;
// The camera context: its type and numbers.
public class CameraContext {
    public enum CameraType { POSITION, ROTATION, SET, RESET, SHAKE }
    public final Player player;
    public final CameraType type;
    public final int x, y, height, speed, zoomSpeed;
    public CameraContext(Player player, CameraType type, int x, int y, int height, int speed, int zoomSpeed) {
        this.player = player; this.type = type; this.x = x; this.y = y; this.height = height; this.speed = speed; this.zoomSpeed = zoomSpeed;
    }
}
