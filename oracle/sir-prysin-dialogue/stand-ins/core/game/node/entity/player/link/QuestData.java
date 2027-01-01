// Sir Prysin's copy (Traiborn's, Ernest the Chicken's), plus getDemonSlayer() (DSlayerDrainPlugin's poured flag),
// recorded "demonSlayer" and answered with the case world's two booleans ("demonSlayer", else both false), written
// in place unrecorded.
// Ernest the Chicken's copy of the content kit's QuestData, plus getDraynorLevers() (ErnestTheChickenPlugin's
// LeverCacheExtension), recorded as "draynorLevers" and answered with the case world's array (from the case's
// "draynorLevers", six booleans, else all true as the original's constructor fills it), written in place unrecorded.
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
 final int oid;private boolean talkedDrezel;
 public QuestData(int oid){this.oid=oid;talkedDrezel=oracle.Oracle.worldFlag("talkedDrezel");}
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
 private static Object leverWorld;private static boolean[] levers;
 public boolean[] getDraynorLevers(){Rec.emit("draynorLevers",oid);Object w=oracle.Oracle.worldObject();if(w!=leverWorld){leverWorld=w;levers=new boolean[6];Arrays.fill(levers,true);
  Object v=oracle.Oracle.worldValue("draynorLevers");if(v!=null)for(int k=0;k<6;k++)levers[k]=Boolean.TRUE.equals(((List)v).get(k));}return levers;}
 private static Object dsWorld;private static boolean[] demonSlayer;
 public boolean[] getDemonSlayer(){Rec.emit("demonSlayer",oid);Object w=oracle.Oracle.worldObject();if(w!=dsWorld){dsWorld=w;demonSlayer=new boolean[2];
  Object v=oracle.Oracle.worldValue("demonSlayer");if(v!=null)for(int k=0;k<2;k++)demonSlayer[k]=Boolean.TRUE.equals(((List)v).get(k));}return demonSlayer;}
 public boolean isTalkedDrezel(){Rec.emit("talkedDrezel",oid);return talkedDrezel;}
 public void setTalkedDrezel(boolean value){Rec.emit("setTalkedDrezel",oid,value);talkedDrezel=value;}
}
