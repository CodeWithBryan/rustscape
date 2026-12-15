package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import java.util.ArrayList;

/**
 * Adapter: DialoguePlugin's members the beacon dialogues use, with the original bodies of npc, player, options,
 * end, loadFile, addOption and sendChoices over the recording interpreter. Not a port.
 */
public abstract class DialoguePlugin {
    protected Player player;
    protected Player.DialogueInterpreter interpreter;
    protected NPC npc;
    public int stage;
    public DialogueFile file;
    protected ArrayList<String> optionNames = new ArrayList<>(10);
    protected ArrayList<DialogueFile> optionFiles = new ArrayList<>(10);
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) {
        this.player = player;
        if (player != null) this.interpreter = player.getDialogueInterpreter();
    }
    public abstract DialoguePlugin newInstance(Player player);
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() {
        if (interpreter != null) interpreter.close();
    }
    public Component npc(final String... messages) {
        if (npc == null) {
            oracle.W.emit("npcById", player.name, getIds()[0], (getIds()[0] > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY).name(), oracle.W.lines(messages));
            return null;
        }
        return interpreter.sendDialogues(npc, npc.getId() > 8591 ? FacialExpression.OLD_NORMAL : FacialExpression.FRIENDLY, messages);
    }
    public Component npc(FacialExpression expression, final String... messages) {
        if (npc == null) {
            oracle.W.emit("npcById", player.name, getIds()[0], expression.name(), oracle.W.lines(messages));
            return null;
        }
        return interpreter.sendDialogues(npc, expression, messages);
    }
    public Component player(final String... messages) { return interpreter.sendDialogues(player, null, messages); }
    public Component player(FacialExpression expression, final String... messages) { return interpreter.sendDialogues(player, expression, messages); }
    public Component options(final String... options) { return interpreter.sendOptions("Select an Option", options); }
    public void loadFile(DialogueFile file) {
        if (file == null) return;
        oracle.W.emit("loadFile", player.name, file.getClass().getSimpleName());
        this.file = file.load(player, npc, interpreter);
        this.file.setDialoguePlugin(this);
        stage = core.tools.DialogueConstKt.START_DIALOGUE;
    }
    public void addOption(String name, DialogueFile file) {
        optionNames.add("Talk about " + name);
        optionFiles.add(file);
    }
    public boolean sendChoices() {
        if (optionNames.size() == 1) {
            loadFile(optionFiles.get(0));
            return false;
        } else if (optionNames.isEmpty()) {
            stage = core.tools.DialogueConstKt.START_DIALOGUE;
            return false;
        } else {
            options(optionNames.toArray(new String[0]));
            stage = core.tools.DialogueConstKt.DIALOGUE_INITIAL_OPTIONS_HANDLE;
            return true;
        }
    }
}
