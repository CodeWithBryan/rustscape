// Recording stand-in for the ActivityData members the Mage Training Arena dialogues read (docs/mta-dialogues.md):
// startedMta, read as "isStartedMta" and written as "setStartedMta", starting from the case's "startedMta" (false
// when absent), and getPizazzPoints(index), recorded as "getPizazzPoints" and answered from the case's "pizazz"
// (a list of four; an index outside it fails as the original's array does; absent: 0). Not a port of ActivityData.
package core.game.node.entity.player.link;
import oracle.Rec;
public class ActivityData {
 final int oid;private boolean startedMta;
 public ActivityData(int oid){this.oid=oid;startedMta=Boolean.TRUE.equals(oracle.Oracle.worldValue("startedMta"));}
 public boolean isStartedMta(){Rec.emit("isStartedMta",oid);return startedMta;}
 public void setStartedMta(boolean value){Rec.emit("setStartedMta",oid,value);startedMta=value;}
 public int getPizazzPoints(int index){Rec.emit("getPizazzPoints",oid,index);Object v=oracle.Oracle.worldValue("pizazz");
  int[] points=new int[4];if(v!=null){java.util.List<?> l=(java.util.List<?>)v;for(int i=0;i<4;i++)points[i]=Rec.n(l.get(i));}return points[index];}
}
