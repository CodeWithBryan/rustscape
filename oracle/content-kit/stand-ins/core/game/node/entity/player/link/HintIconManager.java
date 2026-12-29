// Recording stand-in for HintIconManager.registerHintIcon(player, entity): recorded as "hintIcon" with the player's
// oid and the entity (["npc", oid] for an NPC), answering slot 0. Not a port of HintIconManager.
package core.game.node.entity.player.link;
import oracle.Rec;
public class HintIconManager {
 public static int registerHintIcon(core.game.node.entity.player.Player player,core.game.node.Node entity){
  Rec.emit("hintIcon",player==null?null:player.oid,entity instanceof core.game.node.entity.npc.NPC?java.util.Arrays.asList("npc",((core.game.node.entity.npc.NPC)entity).oid):null);return 0;}
}
