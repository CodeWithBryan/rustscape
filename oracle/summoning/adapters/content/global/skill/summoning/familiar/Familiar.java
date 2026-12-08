package content.global.skill.summoning.familiar;
/** Adapter: a familiar that is not a beast of burden (an NPC, as the original; dismiss compiles only). */
public class Familiar extends core.game.node.entity.npc.NPC {
    public boolean isBurdenBeast() { return false; }
    public void dismiss() { throw new UnsupportedOperationException("not modelled"); }
}
