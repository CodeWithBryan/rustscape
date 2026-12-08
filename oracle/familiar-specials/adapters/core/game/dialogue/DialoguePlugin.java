package core.game.dialogue;
import core.game.node.entity.player.Player;
import oracle.W;
// The wolf dialogue's handle (recorded); the members the familiar classes' dialogue plugins use are compiled only.
public class DialoguePlugin implements core.plugin.Plugin<Player> {
    public Object fireEvent(String identifier, Object... args) { return null; }
    protected Player player;
    protected int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) { this.player = player; }
    public DialoguePlugin newInstance(Player player) { throw new UnsupportedOperationException(); }
    public boolean open(Object... args) { throw new UnsupportedOperationException(); }
    public boolean handle(int interfaceId, int buttonId) { W.emit("dialogue_handle", interfaceId, buttonId); return true; }
    public int[] getIds() { throw new UnsupportedOperationException(); }
    public void end() { throw new UnsupportedOperationException(); }
    public Object npc(String... messages) { throw new UnsupportedOperationException(); }
    public Object player(String... messages) { throw new UnsupportedOperationException(); }
    public Object options(String... options) { throw new UnsupportedOperationException(); }
}
