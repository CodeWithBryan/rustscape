package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
// The wolf dialogue's handle (recorded); the members the familiar classes' dialogue plugins use record one event each
// (npc(...) of a null npc speaks as getIds()[0], as the original's wrapper does).
public class DialoguePlugin implements core.plugin.Plugin<Player> {
    public Object fireEvent(String identifier, Object... args) { return null; }
    protected Player player;
    protected Object npc;
    protected int stage;
    public int stage() { return stage; }
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) { this.player = player; }
    public DialoguePlugin newInstance(Player player) { throw new UnsupportedOperationException(); }
    public boolean open(Object... args) { throw new UnsupportedOperationException(); }
    public boolean handle(int interfaceId, int buttonId) { W.emit("dialogue_handle", interfaceId, buttonId); return true; }
    public int[] getIds() { throw new UnsupportedOperationException(); }
    public void end() { W.emit("end"); }
    public Object npc(String... messages) { W.emit("npc", npc == null ? getIds()[0] : -1, W.list((Object[]) messages)); return null; }
    public Object player(String... messages) { W.emit("player", W.list((Object[]) messages)); return null; }
    public Object options(String... options) { W.emit("options", W.list((Object[]) options)); return null; }
}
