package content.global.travel;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the teleport, recorded. */
public final class EssenceTeleport {
    public static void teleport(NPC npc, Player player) { W.emit("essenceTeleport", npc.getId()); }
}
