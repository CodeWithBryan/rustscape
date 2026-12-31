// The quest kit's GroundItem: the content kit's (droppedBy and getDropper with the original's field behaviour, state
// from the case's "ground" entry [id, x, y, z, uidMatches, dropper]) plus the constructor GroundItem(item, location,
// player) the quest content builds before GroundItemManager.create (unrecorded: the original only stores its
// arguments). Shield of Arrav's copy makes it a Node (ShieldArravPlugin casts its node: the kit's items are not ground
// items, so the cast fails as the original's does on an inventory item). Not a port of GroundItem.
package core.game.node.item;
import oracle.Rec;import core.game.node.entity.player.Player;import core.game.world.map.Location;
public class GroundItem extends core.game.node.Node {
 public final int ref,id,x,y,z;public int amount=1;final boolean uid;Player dropper;
 public GroundItem(int ref,int id,int x,int y,int z,boolean uid,Player dropper){this.ref=ref;this.id=id;this.x=x;this.y=y;this.z=z;this.uid=uid;this.dropper=dropper;}
 public GroundItem(Item item,Location location,Player player){this(-1,item.getId(),location.x,location.y,location.z,false,player);amount=item.getAmount();}
 public boolean droppedBy(Player p){Rec.emit("droppedBy",ref,p.oid);if(uid){dropper=p;return true;}return false;}
 public Player getDropper(){Rec.emit("dropper",ref);return dropper;}
}
