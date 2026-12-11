package content.global.skill.crafting;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the tanning interface's open recorded. */
public final class TanningProduct {
    public static void open(Player player, int npc) { W.emit("tanningOpen", npc); }
}
