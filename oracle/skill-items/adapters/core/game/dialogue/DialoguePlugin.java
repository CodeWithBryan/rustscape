package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the fields the ported dialogue plugins read, and a recorded end(). */
public abstract class DialoguePlugin {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) {
        this.player = player;
        this.interpreter = player == null ? null : player.getDialogueInterpreter();
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() { W.emit("end"); }
    public int getStage() { return stage; }
}
