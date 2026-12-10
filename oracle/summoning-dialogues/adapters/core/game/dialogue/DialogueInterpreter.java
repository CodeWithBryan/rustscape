package core.game.dialogue;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import oracle.W;
/** The dialogue calls the plugins make, recorded (their senders are the dialogue library's, checked by dialogue-oracle). */
public final class DialogueInterpreter {
    public Object sendDialogues(Entity entity, FacialExpression expression, String... messages) {
        String who = entity == null ? null : entity instanceof Player ? "player" : "@" + entity.key;
        W.emit("dialogue", who, expression == null ? null : expression.name(), W.list((Object[]) messages));
        return null;
    }
    public Object sendOptions(Object title, String... options) {
        W.emit("options", title, W.list((Object[]) options));
        return null;
    }
    public boolean open(int dialogueKey, Object... args) {
        W.emit("open", dialogueKey, W.keys(args));
        return true;
    }
    public static int getDialogueKey(String name) {
        return 1 << 16 | name.hashCode();
    }
}
