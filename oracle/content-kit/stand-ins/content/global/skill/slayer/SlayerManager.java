// Recording stand-in for the SlayerManager SlayerMasterDialogue reads. getInstance(player) is unrecorded; the state is
// a copy of the case's "slayer" map ({"started", "taskName", "amount", "tip": [lines], "next": the same keys}), changed by
// generate. Each member records its name with the player's oid:
//   hasStarted() "slayerHasStarted": "started" (absent: false);  hasTask() "slayerHasTask": amount > 0;
//   generate(master) "slayerGenerate" (and the master's name): "next"'s keys copied over the state (absent: no change,
//   as when SlayerUtils.generate finds no task);  getTaskName() "slayerTaskName": "taskName";
//   getAmount() "slayerAmount": "amount" (absent: 0);  getTask() "slayerTask": a Tasks of "tip".
// Not a port of SlayerManager (world::slayer is, with its own corpus).
package content.global.skill.slayer;
import oracle.Rec;import core.game.node.entity.player.Player;import java.util.*;
public final class SlayerManager {
 private final Player player;private SlayerManager(Player player){this.player=player;}
 public static SlayerManager getInstance(Player player){return new SlayerManager(player);}
 // The case's map is not changed (the oracle echoes its case): a copy is made the first time a case's map is seen.
 private static Object seen;private static Map<String,Object> copy=new HashMap<>();
 @SuppressWarnings("unchecked") private static Map<String,Object> state(){Object s=oracle.Oracle.worldValue("slayer");
  if(s!=seen){seen=s;copy=s instanceof Map?new HashMap<>((Map<String,Object>)s):new HashMap<>();}return copy;}
 public boolean hasStarted(){Rec.emit("slayerHasStarted",player.oid);return Boolean.TRUE.equals(state().get("started"));}
 public boolean hasTask(){Rec.emit("slayerHasTask",player.oid);return amount()>0;}
 @SuppressWarnings("unchecked") public void generate(Master master){Rec.emit("slayerGenerate",player.oid,master==null?null:master.name());
  Object next=state().get("next");if(next instanceof Map)state().putAll((Map<String,Object>)next);}
 public String getTaskName(){Rec.emit("slayerTaskName",player.oid);Object v=state().get("taskName");return v==null?null:(String)v;}
 private int amount(){Object v=state().get("amount");return v==null?0:Rec.n(v);}
 public int getAmount(){Rec.emit("slayerAmount",player.oid);return amount();}
 @SuppressWarnings("unchecked") public Tasks getTask(){Rec.emit("slayerTask",player.oid);Object t=state().get("tip");List<Object> l=t instanceof List?(List<Object>)t:new ArrayList<>();
  String[] tip=new String[l.size()];for(int i=0;i<tip.length;i++)tip[i]=(String)l.get(i);return new Tasks(tip);}
}
