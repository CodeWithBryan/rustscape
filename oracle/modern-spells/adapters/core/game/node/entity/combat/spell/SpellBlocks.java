package core.game.node.entity.combat.spell;
import core.game.node.Node;
import oracle.W;
/** Adapter: isBlocked, recorded and answered by the case ("blocked"); SpellBlocks itself is the spells oracle's. */
public final class SpellBlocks {
    public static boolean isBlocked(int spellId, Node node) { W.emit("spellBlocked", spellId, node.getId()); return W.flag("blocked"); }
}
