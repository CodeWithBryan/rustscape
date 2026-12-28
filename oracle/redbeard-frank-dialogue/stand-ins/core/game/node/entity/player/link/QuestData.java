// Redbeard Frank's corpus's copy of the content kit's QuestData (keep the two alike), plus Pirate's Treasure's
// gardenerAttack (TreasureDigPlugin reads it, GardenerNPC sets it), read as "gardenerAttack" and written as
// "setGardenerAttack", starting from the case's "gardenerAttack" (false when absent).
// Stand-in for the saved quest data's members content reads. Dragon Slayer's: getDragonSlayerAttribute and
// getDragonSlayerItem are recorded ("dsAttribute", "dsItem") and answered from the case's "dsAttributes" and "dsItems"
// (lists of the names set); setDragonSlayerAttribute is recorded and changes the case's set for the rest of the case;
// getDragonSlayerItems is the four items' array ("lobster", "bowl", "silk", "wizard" in that order), read and written
// in place, its writes not recorded; getDragonSlayerPlanks/setDragonSlayerPlanks the plank count (the case's
// "dsPlanks", default 0), recorded. Priest in Peril's: talkedDrezel (DrezelMonumentDialogue), read as "talkedDrezel"
// and written as "setTalkedDrezel", starting from the case's "talkedDrezel" (false when absent). Not a port of
// QuestData.
package core.game.node.entity.player.link;
import java.util.*;
import oracle.Rec;
public class QuestData {
 private static final String[] ITEMS={"lobster","bowl","silk","wizard"};
 private static Object world;private static Set<String> attributes;private static boolean[] items;private static int planks;
 final int oid;private boolean talkedDrezel;private boolean gardenerAttack;
 public QuestData(int oid){this.oid=oid;talkedDrezel=oracle.Oracle.worldFlag("talkedDrezel");gardenerAttack=oracle.Oracle.worldFlag("gardenerAttack");}
 private static void state(){Object w=oracle.Oracle.worldObject();if(w==world)return;world=w;
  attributes=new HashSet<>();Object a=oracle.Oracle.worldValue("dsAttributes");if(a!=null)for(Object o:(List)a)attributes.add((String)o);
  items=new boolean[ITEMS.length];Object i=oracle.Oracle.worldValue("dsItems");if(i!=null)for(int k=0;k<ITEMS.length;k++)items[k]=((List)i).contains(ITEMS[k]);
  planks=oracle.Oracle.worldInt("dsPlanks",0);}
 public boolean getDragonSlayerAttribute(String key){Rec.emit("dsAttribute",oid,key);state();return attributes.contains(key);}
 public void setDragonSlayerAttribute(String key,boolean value){Rec.emit("setDsAttribute",oid,key,value);state();if(value)attributes.add(key);else attributes.remove(key);}
 public boolean getDragonSlayerItem(String key){Rec.emit("dsItem",oid,key);state();int k=Arrays.asList(ITEMS).indexOf(key);if(k<0)throw new IllegalStateException("no Dragon Slayer item "+key);return items[k];}
 public boolean[] getDragonSlayerItems(){Rec.emit("dsItems",oid);state();return items;}
 public int getDragonSlayerPlanks(){Rec.emit("dsPlanks",oid);state();return planks;}
 public void setDragonSlayerPlanks(int value){Rec.emit("setDsPlanks",oid,value);state();planks=value;}
 public boolean isTalkedDrezel(){Rec.emit("talkedDrezel",oid);return talkedDrezel;}
 public void setTalkedDrezel(boolean value){Rec.emit("setTalkedDrezel",oid,value);talkedDrezel=value;}
 public boolean isGardenerAttack(){Rec.emit("gardenerAttack",oid);return gardenerAttack;}
 public void setGardenerAttack(boolean value){Rec.emit("setGardenerAttack",oid,value);gardenerAttack=value;}
}
