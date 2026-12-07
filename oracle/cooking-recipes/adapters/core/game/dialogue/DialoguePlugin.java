package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the player field and the abstract members. */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    public int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    @Override public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
