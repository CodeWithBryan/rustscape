package core.game.node.entity.impl;
import oracle.W;
/** Adapter: the declared combat level. */
public final class Properties {
    public int getCurrentCombatLevel() { W.emit("combatLevel"); return W.number("combat"); }
}
