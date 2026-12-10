package core.game.node.entity.combat;
import oracle.W;
/** Adapter: the declared next attack tick; the writes are recorded. */
public final class CombatPulse {
    public int getNextAttack() { W.emit("nextAttack"); return W.number("nextAttack"); }
    public void setNextAttack(int ticks) { W.emit("setNextAttack", ticks); }
    public void stop() { W.emit("stopCombat"); }
    public void setHandler(CombatSwingHandler handler) { W.emit("setHandler", handler.getClass().getName()); }
}
