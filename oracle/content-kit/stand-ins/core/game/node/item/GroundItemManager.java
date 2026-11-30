// Recording stand-in: GroundItemManager.get(id, location, player), recorded as "groundItem" with the id and the
// location, answering the case's ground item of that id at that location (the first listed), or null. Which item
// the original's chunk walk returns (privacy, removal) is the case's choice. Not a port of GroundItemManager.
package core.game.node.item;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;
public class GroundItemManager {
 public static GroundItem get(int itemId,Location location,Player player){
  Rec.emit("groundItem",itemId,location.x,location.y,location.z,player==null?null:player.oid);
  for(GroundItem g:oracle.Oracle.ground())if(g.id==itemId&&g.x==location.x&&g.y==location.y&&g.z==location.z)return g;
  return null;
 }
}
