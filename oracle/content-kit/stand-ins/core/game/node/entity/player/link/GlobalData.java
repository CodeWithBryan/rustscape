// Recording stand-in for the GlobalData members content reads: tutorClaim, read as "tutorClaim" and written as
// "setTutorClaim", starting from the case's "tutorClaim" (0 when absent). Not a port of GlobalData.
package core.game.node.entity.player.link;
import oracle.Rec;
public class GlobalData {
 final int oid;private long tutorClaim;
 public GlobalData(int oid){this.oid=oid;Object v=oracle.Oracle.worldValue("tutorClaim");tutorClaim=v==null?0L:((Number)v).longValue();}
 public long getTutorClaim(){Rec.emit("tutorClaim",oid);return tutorClaim;}
 public void setTutorClaim(long value){Rec.emit("setTutorClaim",oid,value);tutorClaim=value;}
}
