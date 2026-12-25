package core.game.dialogue;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import oracle.W;

/**
 * Adapter: the interpreter members the classes call, each recorded (a speaker by its trace name); open(file, args)
 * hands the file its player and NPC argument as EmptyPlugin.open does and keeps it for the driver, which runs its
 * handle button by button. The interpreter itself is world::dialogue's (its own corpora). Not a port.
 */
public class DialogueInterpreter {
    private final Player player;
    public DialogueInterpreter(Player player) { this.player = player; }
    private static Object args(Object... args) {
        org.json.simple.JSONArray a = new org.json.simple.JSONArray();
        for (Object o : args) a.add(o instanceof Entity || o instanceof core.game.node.scenery.Scenery ? W.name(o) : o == null ? null : o.getClass().getSimpleName());
        return a;
    }
    public boolean open(int key, Object... args) {
        W.emit("openId", key, args(args));
        return true;
    }
    public void open(DialogueFile file, Object... args) {
        W.emit("openFile", file.getClass().getSimpleName(), args(args));
        file.setPlayer(player);
        file.setNpc(args.length > 0 && args[0] instanceof NPC ? (NPC) args[0] : null);
        file.setStage(0);
        W.file = file;
    }
    public Component sendDialogue(String... messages) {
        W.emit("dialogueLines", W.list((Object[]) messages));
        return new Component(210 + messages.length);
    }
    public Component sendDialogues(int npcId, FacialExpression expression, String... messages) {
        W.emit("npcDialogue", npcId, expression == null ? null : expression.name(), false, W.list((Object[]) messages));
        return new Component(240 + messages.length);
    }
    public Component sendDialogues(int npcId, FacialExpression expression, boolean hide, String... messages) {
        W.emit("npcDialogue", npcId, expression == null ? null : expression.name(), hide, W.list((Object[]) messages));
        return new Component(240 + messages.length);
    }
    public Component sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        W.emit("entityDialogue", W.name(entity), expression == null ? null : expression.name(), W.list((Object[]) messages));
        return new Component(240 + messages.length);
    }
    public Component sendOptions(String title, String... options) {
        W.emit("options", title, W.list((Object[]) options));
        return new Component(228 + options.length);
    }
    public void addAction(DialogueAction action) {
        W.emit("addAction");
        W.action = action;
    }
    public boolean close() { W.emit("closeDialogue"); return true; }
}
