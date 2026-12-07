// Recording stand-in for EssenceTeleport.teleport(npc, player) (the Kotlin object's @JvmStatic member, called from
// Java content), recorded as "essenceTeleport" with the NPC's and the player's oids. Not a port of EssenceTeleport:
// its animation, projectile, pulse and teleport are not modelled.
package content.global.travel;
import oracle.Rec;import core.game.node.entity.npc.NPC;import core.game.node.entity.player.Player;
public final class EssenceTeleport {
 public static void teleport(NPC npc,Player player){Rec.emit("essenceTeleport",npc==null?null:npc.oid,player==null?null:player.oid);}
}
