// Stand-in for the CameraContext the Rising Sun's drink sends: the original's constructor (player, type, x, y, height,
// speed, zoomSpeed), its values kept for PacketRepository's record. The CameraType constants are the original's names
// (without their opcodes). Not a port of CameraContext.
package core.net.packet.context;
import core.game.node.entity.player.Player;
public final class CameraContext {
 public static enum CameraType { POSITION, ROTATION, SET, SHAKE, RESET }
 public final Player player;public final CameraType type;public final int x,y,height,speed,zoomSpeed;
 public CameraContext(Player player,CameraType type,int x,int y,int height,int speed,int zoomSpeed){this.player=player;this.type=type;this.x=x;this.y=y;this.height=height;this.speed=speed;this.zoomSpeed=zoomSpeed;}
}
