package core.game.dialogue;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: DialoguePlugin's members the trawler dialogues use; end() records and closes the interpreter's dialogue. */
public abstract class DialoguePlugin {
    protected Player player;
    public int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) { this.player = player; }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() {
        W.emit("end", player.name);
        player.getDialogueInterpreter().current = null;
    }
    public Player getPlayer() { return player; }
    public int getStage() { return stage; }
    public void setStage(int s) { stage = s; }
}
