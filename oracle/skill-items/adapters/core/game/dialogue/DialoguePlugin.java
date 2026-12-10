package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the fields the ported dialogue plugins read, and a recorded end(). */
public abstract class DialoguePlugin {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected int stage;
    protected core.game.node.entity.npc.NPC npc;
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
    /** npc(messages): the `npc` field speaking, or the plugin's first key when it is null. */
    @SuppressWarnings("unchecked")
    public Object npc(String... messages) {
        org.json.simple.JSONArray lines = new org.json.simple.JSONArray();
        for (String m : messages) lines.add(m);
        W.emit("npc", npc == null, lines);
        return null;
    }
    /** player(messages): sendDialogues(player, null, messages). */
    @SuppressWarnings("unchecked")
    public Object player(String... messages) {
        org.json.simple.JSONArray lines = new org.json.simple.JSONArray();
        for (String m : messages) lines.add(m);
        W.emit("player", lines);
        return null;
    }
    /** options(options): interpreter.sendOptions("Select an Option", options). */
    @SuppressWarnings("unchecked")
    public Object options(String... options) {
        org.json.simple.JSONArray list = new org.json.simple.JSONArray();
        for (String o : options) list.add(o);
        W.emit("sendDialogueOptions", "Select an Option", list);
        return null;
    }
    public int getStage() { return stage; }
}
