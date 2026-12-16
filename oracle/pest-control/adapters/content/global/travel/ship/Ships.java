package content.global.travel.ship;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the two Pest Control crossings; sail is recorded. */
public enum Ships {
    PORT_SARIM_TO_PEST_CONTROL, PEST_TO_PORT_SARIM;
    public void sail(Player player) { W.emit("sail", player, name()); }
}
