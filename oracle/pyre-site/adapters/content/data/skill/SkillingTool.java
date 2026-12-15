package content.data.skill;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the tools; getHatchet answers the player's declared "hatchet" and records it. Not a port. */
public enum SkillingTool {
    BRONZE_AXE, IRON_AXE, STEEL_AXE, BLACK_AXE, MITHRIL_AXE, ADAMANT_AXE, RUNE_AXE, DRAGON_AXE,
    HATCHET_CLASS1, HATCHET_CLASS2, HATCHET_CLASS3, HATCHET_CLASS4, HATCHET_CLASS5, INFERNO_ADZE;
    public static SkillingTool getHatchet(Player player) {
        W.emit("getHatchet", player.name, player.hatchet);
        return player.hatchet == null ? null : valueOf(player.hatchet);
    }
}
