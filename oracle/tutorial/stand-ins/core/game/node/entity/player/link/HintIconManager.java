// Recording stand-in for HintIconManager: the static registerHintIcon overloads TutorialStage calls, recorded as
// "registerHintIcon" with the player's oid and the target (["npc", oid] for an NPC, [x, y, z] for a location) and,
// for the seven-argument one, its arrow, model, slot, height and target type; each answers the case's next slot
// ("hintSlots", in order; 0 once used up). removeHintIcon(player, slot) is recorded "removeHintIcon";
// freeSlot() on the player's manager "freeSlot", answered by the case's "freeSlot" (0 when absent).
package core.game.node.entity.player.link;
import oracle.Rec;import core.game.node.Node;import core.game.node.entity.player.Player;import core.game.node.entity.npc.NPC;import core.game.world.map.Location;
public class HintIconManager {
 public static final int MAXIMUM_SIZE = 8;
 final int oid;public HintIconManager(int oid){this.oid=oid;}
 static Object target(Node n){if(n instanceof NPC)return java.util.Arrays.asList("npc",((NPC)n).oid);if(n instanceof Location){Location l=(Location)n;return java.util.Arrays.asList(l.x,l.y,l.z);}return n==null?null:n.getClass().getSimpleName();}
 static Object world;static int used;
 static int slot(){Object now=oracle.Oracle.worldObject();if(now!=world){world=now;used=0;}Object s=oracle.Oracle.worldValue("hintSlots");
  if(s instanceof java.util.List&&used<((java.util.List<?>)s).size())return Rec.n(((java.util.List<?>)s).get(used++));used++;return 0;}
 public static int registerHintIcon(Player player,Node target){Rec.emit("registerHintIcon",player.oid,target(target));return slot();}
 public static int registerHintIcon(Player player,Node target,int arrowId,int modelId,int slot,int height,int targetType){Rec.emit("registerHintIcon",player.oid,target(target),arrowId,modelId,slot,height,targetType);return slot();}
 public static void removeHintIcon(Player player,int slot){Rec.emit("removeHintIcon",player.oid,slot);}
 public int freeSlot(){Rec.emit("freeSlot",oid);return oracle.Oracle.worldInt("freeSlot",0);}
}
