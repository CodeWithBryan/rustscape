// Recording stand-in for one BodyPart of the appearance cache: getLook/getColor recorded "look"/"color" with the
// player's oid and the part's index and answered from the case's "looks"/"colors" (index -> value; 0 when absent);
// changeLook/changeColor recorded "changeLook"/"changeColor" with the value. Not a port of BodyPart.
package core.game.node.entity.player.link.appearance;
import oracle.Rec;
public class BodyPart {
 final int oid,index;public BodyPart(int oid,int index){this.oid=oid;this.index=index;}
 public int getLook(){Rec.emit("look",oid,index);return oracle.Oracle.worldMapInt("looks",String.valueOf(index),0);}
 public int getColor(){Rec.emit("color",oid,index);return oracle.Oracle.worldMapInt("colors",String.valueOf(index),0);}
 public void changeLook(int look){Rec.emit("changeLook",oid,index,look);}
 public void changeColor(int color){Rec.emit("changeColor",oid,index,color);}
}
