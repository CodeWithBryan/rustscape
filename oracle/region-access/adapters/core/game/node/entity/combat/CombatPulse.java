package core.game.node.entity.combat;
import core.game.node.Node;
import core.game.node.entity.npc.NPC;
import oracle.W;
/** Adapter: attack and isAttacking of an NPC's combat pulse, recorded; the answer declared. */
public final class CombatPulse {
    private final NPC npc;
    public CombatPulse(NPC npc) { this.npc = npc; }
    public void attack(Node victim) { W.emit("attack", npc.index); }
    public boolean isAttacking() { W.emit("isAttacking", npc.index); return W.npcFlag("attacking", npc.index); }
}
