package core.game.dialogue;

import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import oracle.W;

/** Adapter: the interpreter members the arena classes call, recorded under the player's name; actions are kept. */
public final class DialogueInterpreter {
    private final Player player;
    public final List<DialogueAction> actions = new ArrayList<>();
    public DialoguePlugin current;
    public DialogueInterpreter(Player player) { this.player = player; }
    public Object sendDialogue(String... messages) { W.emit("dialogue", player.name, Arrays.asList(messages)); return null; }
    public void addAction(DialogueAction action) { W.emit("addAction", player.name); actions.add(action); }
    public Object sendItemMessage(final Item item, String... messages) {
        W.emit("itemMessage", player.name, item.getId(), Arrays.asList(messages));
        return null;
    }
}
