package content.global.skill.slayer;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the player's declared face mask. */
public final class SlayerEquipmentFlags {
    public static boolean hasFaceMask(Player player) {
        W.emit("hasFaceMask", player.name);
        return Boolean.TRUE.equals(W.player(player.name).get("faceMask"));
    }
}
