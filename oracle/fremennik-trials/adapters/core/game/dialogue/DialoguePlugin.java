package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;

/** Adapter: the DialoguePlugin members ManniDialogue's compilation needs (only its DrinkingPulse is driven: they throw). Not a port. */
public abstract class DialoguePlugin {
    protected Player player;
    public NPC npc;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    private static Component no() { throw new IllegalStateException("ManniDialogue's dialogue is its own corpus's"); }
    public Component npc(String... messages) { return no(); }
    public Component npc(FacialExpression expression, String... messages) { return no(); }
    public Component player(String... messages) { return no(); }
    public Component player(FacialExpression expression, String... messages) { return no(); }
    public Component npcl(FacialExpression expr, String msg) { return no(); }
    public Component playerl(FacialExpression expr, String msg) { return no(); }
    public Component options(String... options) { return no(); }
    public void end() { no(); }
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract DialoguePlugin newInstance(Player player);
    public abstract int[] getIds();
}
