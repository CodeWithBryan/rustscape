// Recording stand-in for a ground item: droppedBy and getDropper with the original's field behaviour (droppedBy
// stores the player as the dropper when the uid matches). Its state comes from the case's "ground" entry
// [id, x, y, z, uidMatches, dropper] (dropper: "self", "other" or null). Not a port of GroundItem.
package core.game.node.item;
import oracle.Rec;import core.game.node.entity.player.Player;
public class GroundItem {
 public final int ref,id,x,y,z;final boolean uid;Player dropper;
 public GroundItem(int ref,int id,int x,int y,int z,boolean uid,Player dropper){this.ref=ref;this.id=id;this.x=x;this.y=y;this.z=z;this.uid=uid;this.dropper=dropper;}
 public boolean droppedBy(Player p){Rec.emit("droppedBy",ref,p.oid);if(uid){dropper=p;return true;}return false;}
 public Player getDropper(){Rec.emit("dropper",ref);return dropper;}
}
