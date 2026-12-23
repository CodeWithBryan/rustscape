// Recording stand-in for the QuestData members content reads: talkedDrezel (DrezelMonumentDialogue), read as
// "talkedDrezel" and written as "setTalkedDrezel", starting from the case's "talkedDrezel" (false when absent). Not a
// port of QuestData.
package core.game.node.entity.player.link;
import oracle.Rec;
public class QuestData {
 final int oid;private boolean talkedDrezel;
 public QuestData(int oid){this.oid=oid;talkedDrezel=oracle.Oracle.worldFlag("talkedDrezel");}
 public boolean isTalkedDrezel(){Rec.emit("talkedDrezel",oid);return talkedDrezel;}
 public void setTalkedDrezel(boolean value){Rec.emit("setTalkedDrezel",oid,value);talkedDrezel=value;}
}
