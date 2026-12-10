// Replaces the dialogue-dsl PacketRepository for the barcrawl oracle: the same ChildPositionContext record, plus a
// CameraContext, recorded as "camera" with the packet class's simple name, the player's oid, the camera type's name and
// x, y, height, speed and zoomSpeed. Not a port of PacketRepository.
package core.net.packet;
import oracle.Rec;import core.net.packet.context.CameraContext;import core.net.packet.context.ChildPositionContext;
public class PacketRepository {
 public static void send(Class<?> type,Object context){
  if(context instanceof CameraContext){CameraContext c=(CameraContext)context;
   Rec.emit("camera",type.getSimpleName(),c.player==null?null:c.player.oid,c.type==null?null:c.type.name(),c.x,c.y,c.height,c.speed,c.zoomSpeed);return;}
  ChildPositionContext c=(ChildPositionContext)context;Rec.emit("childPosition",type.getSimpleName(),c.player==null?null:c.player.oid,c.iface,c.child,c.x,c.y);}
}
