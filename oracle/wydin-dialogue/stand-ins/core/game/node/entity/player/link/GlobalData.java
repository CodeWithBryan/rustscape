// Recording stand-in for the GlobalData members content reads: the kit's tutorClaim, and the banana plantation's and
// Wydin's fields (luthasTask, karamjaBananas, wydinEmployee), each read as "globalGet" and written as "globalSet" with
// its name, starting from the case's value (false or 0 when absent). Not a port of GlobalData.
package core.game.node.entity.player.link;
import oracle.Rec;
public class GlobalData {
 final int oid;private long tutorClaim;private boolean luthasTask,wydinEmployee;private int karamjaBananas;
 public GlobalData(int oid){this.oid=oid;Object v=oracle.Oracle.worldValue("tutorClaim");tutorClaim=v==null?0L:((Number)v).longValue();
  luthasTask=Boolean.TRUE.equals(oracle.Oracle.worldValue("luthasTask"));wydinEmployee=Boolean.TRUE.equals(oracle.Oracle.worldValue("wydinEmployee"));
  Object b=oracle.Oracle.worldValue("karamjaBananas");karamjaBananas=b==null?0:((Number)b).intValue();}
 public long getTutorClaim(){Rec.emit("tutorClaim",oid);return tutorClaim;}
 public void setTutorClaim(long value){Rec.emit("setTutorClaim",oid,value);tutorClaim=value;}
 public boolean isLuthasTask(){Rec.emit("globalGet","luthasTask");return luthasTask;}
 public void setLuthasTask(boolean value){Rec.emit("globalSet","luthasTask",value);luthasTask=value;}
 public int getKaramjaBananas(){Rec.emit("globalGet","karamjaBananas");return karamjaBananas;}
 public void setKaramjaBannanas(int value){Rec.emit("globalSet","karamjaBananas",value);karamjaBananas=value;}
 public boolean isWydinEmployee(){Rec.emit("globalGet","wydinEmployee");return wydinEmployee;}
 public void setWydinEmployee(boolean value){Rec.emit("globalSet","wydinEmployee",value);wydinEmployee=value;}
}
