// Compile-only stand-in for CameraContext (GDiplomacyCutscene.open).
package core.net.packet.context;
public class CameraContext {
 public enum CameraType{POSITION,ROTATION}
 public CameraContext(core.game.node.entity.player.Player p,CameraType t,int x,int y,int height,int speed,int other){throw new IllegalStateException("CameraContext");}
}
