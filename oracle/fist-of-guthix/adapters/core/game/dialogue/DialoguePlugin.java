package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.player.Player;

/**
 * Adapter: DialoguePlugin's members ReggieDialogue uses, with the original bodies of npc (by the plugin's first id
 * when no NPC is set), options and end over the recording interpreter. Not a port.
 */
public abstract class DialoguePlugin {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected Object npc;
    public int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) {
        this.player = player;
        if (player != null) this.interpreter = player.getDialogueInterpreter();
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() {
        if (interpreter != null) interpreter.close();
    }
    public Component npc(final String... messages) {
        // `npc == null`: the plugin's first id (ReggieDialogue never sets npc).
        return interpreter.sendDialogues(getIds()[0], getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    public Component options(final String... options) { return interpreter.sendOptions("Select an Option", options); }
}
