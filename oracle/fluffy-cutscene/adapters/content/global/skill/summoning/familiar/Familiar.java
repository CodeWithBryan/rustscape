package content.global.skill.summoning.familiar;
/** Adapter: the case's familiar (labelled "familiar"); dismiss is recorded. */
public class Familiar extends core.game.node.entity.npc.NPC {
    public Familiar() { super(6829); }
    public void dismiss() { oracle.W.emit("familiarDismiss", oracle.W.label(this)); }
}
