package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: the fields and senders the classes use, recorded. */
public abstract class DialoguePlugin implements Plugin<Player> {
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
    public Object fireEvent(String identifier, Object... args) { return null; }
    public void end() { W.emit("end", (long) player.idx); }
    public int getStage() { return stage; }
    public Object player(String... messages) { W.emit("player", (long) player.idx, (Object) messages); return null; }
    public Object npc(int id, String... messages) { W.emit("npcLine", (long) player.idx, id, (Object) messages); return null; }
}
