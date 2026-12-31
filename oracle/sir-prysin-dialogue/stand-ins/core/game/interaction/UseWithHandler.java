// Sir Prysin's copy of the content kit's UseWithHandler, with getDestination(player, with) (DSlayerDrainPlugin
// overrides it; the walk is not modelled, so nothing here calls it: null, the original's default). The kit's:
// Recording stand-in for UseWithHandler (RestlessGhostSkull): the type constants, the allowed nodes, addHandler
// (recorded as "addHandler" with the id, the type and the handler's class name; kept in this case world's registry for
// ops/useWith.java) and the abstract handle. UseWithHandler.run (the walk, the pulse) is not modelled: the useWith
// action calls handle directly for the first handler at the target that allows the used item.
package core.game.interaction;
import oracle.Rec;import java.util.*;
public abstract class UseWithHandler implements core.plugin.Plugin<Object> {
 public static final int ITEM_TYPE=0;public static final int NPC_TYPE=1;public static final int OBJECT_TYPE=2;public static final int PLAYER_TYPE=3;
 private static Object world;private static final Map<Integer,List<UseWithHandler>> HANDLERS=new HashMap<>();
 private final int[] allowedNodes;
 public UseWithHandler(int... allowedNodes){this.allowedNodes=allowedNodes;}
 public static void addHandler(int id,int type,UseWithHandler handler){
  Rec.emit("addHandler",id,type,handler==null?null:handler.getClass().getName());
  if(world!=oracle.Oracle.npcs){world=oracle.Oracle.npcs;HANDLERS.clear();}
  HANDLERS.computeIfAbsent(id|type<<16,k->new ArrayList<>()).add(handler);}
 /** The case world's handlers at a key (an unrecorded harness lookup). */
 public static List<UseWithHandler> kitHandlers(int id,int type){if(world!=oracle.Oracle.npcs)return Collections.emptyList();return HANDLERS.getOrDefault(id|type<<16,Collections.emptyList());}
 public boolean kitAllows(int nodeId){if(allowedNodes==null)return false;for(int n:allowedNodes)if(n==nodeId)return true;return false;}
 public Object fireEvent(String identifier,Object... args){return null;}
 public abstract boolean handle(NodeUsageEvent event);
 public core.game.world.map.Location getDestination(core.game.node.entity.player.Player player,core.game.node.Node with){return null;}
}
