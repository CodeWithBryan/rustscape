package core.game.dialogue;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
/** Adapter: the members LeverDialogue uses; init, options and end keep the original bodies. */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) {
        this.player = player;
        this.interpreter = player != null ? player.getDialogueInterpreter() : null;
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void init() {
        for (int id : getIds()) {
            DialogueInterpreter.add(id, this);
        }
    }
    public void end() {
        if (interpreter != null) {
            interpreter.close();
        }
    }
    public Object options(String... options) {
        return interpreter.sendOptions("Select an Option", options);
    }
    public int getStage() { return stage; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
