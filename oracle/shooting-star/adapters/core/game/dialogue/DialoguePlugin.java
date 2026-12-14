package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the fields and senders StarSpriteDialogue uses, recorded (the line split of npcl/playerl is the interpreter's). */
public abstract class DialoguePlugin {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected NPC npc;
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
    /** Pinned: the interpreter's sendDialogue. */
    public Object sendDialogue(String... messages) { return interpreter.sendDialogue(messages); }
    public Object npc(String... messages) { W.emit("npc", (Object) messages); return null; }
    public Object player(String... messages) { W.emit("player", (Object) messages); return null; }
    public Object options(String... options) { W.emit("options", (Object) options); return null; }
    public Object npcl(FacialExpression expr, String msg) { W.emit("npcl", expr.name(), msg); return null; }
    public Object playerl(FacialExpression expr, String msg) { W.emit("playerl", expr.name(), msg); return null; }
}
