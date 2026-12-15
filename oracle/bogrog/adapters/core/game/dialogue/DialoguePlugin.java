package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;

/**
 * Adapter: the fields and helpers BogrogDialogue uses. npc and player
 * record what DialogueInterpreter.sendDialogues is given (the original's
 * expression choice is transcribed), options what sendOptions is given, end
 * the interpreter's close.
 */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected NPC npc;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    public int getStage() { return stage; }
    public Component npc(final String... messages) {
        if (npc == null) {
            W.emit("npcIdDialogue", getIds()[0], getIds()[0] > 8591 ? "OLD_NORMAL" : "FRIENDLY", W.list((Object[]) messages));
            return null;
        }
        W.emit("npcDialogue", npc.getId() > 8591 ? "OLD_NORMAL" : "FRIENDLY", W.list((Object[]) messages));
        return null;
    }
    public Component player(final String... messages) {
        W.emit("playerDialogue", W.list((Object[]) messages));
        return null;
    }
    public Component options(final String... options) {
        W.emit("options", W.list((Object[]) options));
        return null;
    }
    public void end() {
        W.emit("end");
    }
}
