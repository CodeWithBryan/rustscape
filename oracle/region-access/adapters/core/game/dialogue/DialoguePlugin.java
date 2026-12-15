package core.game.dialogue;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the shape KeldagrimPlugin.kt's GETrapdoorDialogue compiles against (not driven). */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    public int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract boolean open(Object... args);
    public abstract DialoguePlugin newInstance(Player player);
    public abstract int[] getIds();
    public void end() {}
    public Component options(final String... options) { return null; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
