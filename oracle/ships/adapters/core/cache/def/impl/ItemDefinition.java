package core.cache.def.impl;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: canEnterEntrana (world::entrana's own corpus checks it) answered from the case's "entrana". */
public final class ItemDefinition {
    public static boolean canEnterEntrana(Player player) {
        W.emit("canEnterEntrana");
        return W.flag("entrana");
    }
}
