// Recording stand-in for the ActivityData member content reads: elnockSupplies (ElnockInquisitorDialogue), read as
// "isElnockSupplies" and written as "setElnockSupplies", starting from the case's "elnockSupplies" (false when
// absent). Not a port of ActivityData.
package core.game.node.entity.player.link;
import oracle.Rec;
public class ActivityData {
 final int oid;private boolean elnockSupplies;
 public ActivityData(int oid){this.oid=oid;elnockSupplies=Boolean.TRUE.equals(oracle.Oracle.worldValue("elnockSupplies"));}
 public boolean isElnockSupplies(){Rec.emit("isElnockSupplies",oid);return elnockSupplies;}
 public void setElnockSupplies(boolean value){Rec.emit("setElnockSupplies",oid,value);elnockSupplies=value;}
}
