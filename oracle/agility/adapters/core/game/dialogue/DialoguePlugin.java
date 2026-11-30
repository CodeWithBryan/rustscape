package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
// The members BarbarianGuardDialogue compiles against; the dialogue is registered, never run, by the corpus.
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    public int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public DialoguePlugin newInstance(Player player) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
    public boolean open(Object... args) { return false; }
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public Object npc(String... messages) { return null; }
    public Object player(String... messages) { return null; }
    public Object options(String... options) { return null; }
    public void end() {}
}
