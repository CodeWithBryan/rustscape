package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the player, the interpreter, the pinned two constructors and init, and the abstract methods. */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    public int stage;
    /* DIALOGUE_PLUGIN_PLAYER */
    public DialoguePlugin() {}
    /* DIALOGUE_PLUGIN_INIT */
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    @Override public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
}
