package core.game.dialogue;

import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the members SpellbookSwapDialogue uses; its interpreter's options and end() are recorded. */
public abstract class DialoguePlugin {
    protected Player player;
    protected Interpreter interpreter;
    protected int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) { this.player = player; this.interpreter = new Interpreter(); }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    /** end(): the interpreter's close of this dialogue. */
    public void end() { W.emit("endDialogue"); }
    public int getStage() { return stage; }
    public static final class Interpreter {
        public Object sendOptions(Object title, String... options) { W.emit("options", title, String.join("|", options)); return null; }
    }
}
