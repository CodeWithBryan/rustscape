package core.game.node.entity.combat;
import oracle.W;
/** Adapter: the case's `combat` flag. */
public final class CombatPulse {
    public boolean isInCombat() { W.emit("isInCombat"); return W.flag("combat"); }
}
