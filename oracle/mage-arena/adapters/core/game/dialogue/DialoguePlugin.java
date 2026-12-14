package core.game.dialogue;

import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import java.util.Arrays;
import oracle.W;

/** Adapter: DialoguePlugin's members the arena dialogues use, recorded; init() registers by id (ClassScanner's DIALOGUE branch). */
public abstract class DialoguePlugin implements Plugin<Player> {
    protected Player player;
    protected NPC npc;
    protected DialogueInterpreter interpreter;
    public int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) {
        this.player = player;
        this.interpreter = player == null ? null : player.getDialogueInterpreter();
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public Object fireEvent(String identifier, Object... args) { return null; }
    public void init() {
        for (int id : getIds()) {
            W.emit("dialoguePlugin", id);
            W.dialogues.put(id, this);
        }
    }
    public Object npc(String... messages) {
        W.emit("npc", player.name, npc.name, Arrays.asList(messages));
        return null;
    }
    public Object player(String... messages) {
        W.emit("player", player.name, Arrays.asList(messages));
        return null;
    }
    public void options(String... options) { W.emit("options", player.name, "Select an Option", Arrays.asList(options)); }
    public void end() {
        W.emit("end", player.name);
        interpreter.current = null;
    }
}
