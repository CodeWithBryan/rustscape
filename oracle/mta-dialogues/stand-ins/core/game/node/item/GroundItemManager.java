// The Elnock Inquisitor port's overlay file (oracle/elnock-inquisitor-dialogue/stand-ins, copied: keep the two alike),
// for the Mage Training Arena dialogues (docs/mta-dialogues.md).
// The content kit's GroundItemManager (copied: keep the two alike) plus create(item, player), recorded as
// "groundCreatePlayer" with the item and the player's oid, as the quest kit's records it. Not a port of
// GroundItemManager.
package core.game.node.item;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;
public class GroundItemManager {
 public static GroundItem get(int itemId,Location location,Player player){
  Rec.emit("groundItem",itemId,location.x,location.y,location.z,player==null?null:player.oid);
  for(GroundItem g:oracle.Oracle.ground())if(g.id==itemId&&g.x==location.x&&g.y==location.y&&g.z==location.z)return g;
  return null;
 }
 public static GroundItem create(Item item,Player player){Rec.emit("groundCreatePlayer",item.getId(),item.getAmount(),player==null?null:player.oid);return null;}
}
