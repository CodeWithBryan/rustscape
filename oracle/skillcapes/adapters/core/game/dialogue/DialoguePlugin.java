package core.game.dialogue;
import core.game.node.entity.player.Player;
/** Adapter: the shape of a dialogue plugin; the cape dialogues compile against it and are not driven. */
public abstract class DialoguePlugin {
    protected Player player;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void options(String... options) {}
    public void end() {}
}
