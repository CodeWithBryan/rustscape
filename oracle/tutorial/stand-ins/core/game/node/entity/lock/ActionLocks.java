// Recording stand-in for the ActionLocks TutorialStage reaches: lockMovement(ticks) and unlockMovement().
package core.game.node.entity.lock;
import oracle.Rec;
public class ActionLocks {
 final int oid;public ActionLocks(int oid){this.oid=oid;}
 public void lockMovement(int ticks){Rec.emit("lockMovement",oid,ticks);}
 public void unlockMovement(){Rec.emit("unlockMovement",oid);}
}
