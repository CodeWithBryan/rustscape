// A copy of oracle/quest-kit/stand-ins/core/game/node/item/GroundItemManager.java (a port has one overlay folder): keep the two alike.
// The quest kit's GroundItemManager: the content kit's get (recorded as "groundItem", answered from the case's
// ground items) plus the creates the quest content calls when an add does not fit: create(item, location, player)
// and create(groundItem), recorded as "groundCreate" with the item's id and amount, the location and the owner's
// oid, and create(item, player), recorded as "groundCreatePlayer" with the item and the player's oid. Each answers
// the ground item. Not a port of GroundItemManager.
package core.game.node.item;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;import java.util.Arrays;
public class GroundItemManager {
 public static GroundItem get(int itemId,Location location,Player player){
  Rec.emit("groundItem",itemId,location.x,location.y,location.z,player==null?null:player.oid);
  for(GroundItem g:oracle.Oracle.ground())if(g.id==itemId&&g.x==location.x&&g.y==location.y&&g.z==location.z)return g;
  return null;
 }
 public static GroundItem create(Item item,Location location,Player player){return create(new GroundItem(item,location,player));}
 public static GroundItem create(GroundItem g){
  Rec.emit("groundCreate",g.id,g.amount,Arrays.asList(g.x,g.y,g.z),g.dropper==null?null:g.dropper.oid);return g;}
 public static GroundItem create(Item item,Player player){Rec.emit("groundCreatePlayer",item.getId(),item.getAmount(),player==null?null:player.oid);
  return new GroundItem(-1,item.getId(),0,0,0,false,player);}
}
