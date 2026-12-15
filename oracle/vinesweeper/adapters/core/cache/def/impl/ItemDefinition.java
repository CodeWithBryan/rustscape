package core.cache.def.impl;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: canEnterEntrana is the player's declared answer. */
public final class ItemDefinition {
    public static boolean canEnterEntrana(Player p) {
        boolean ok = !W.flag(p, "armed");
        W.emit("canEnterEntrana", p.name, ok);
        return ok;
    }
}
