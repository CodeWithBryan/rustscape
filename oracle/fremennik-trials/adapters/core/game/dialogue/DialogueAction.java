package core.game.dialogue;

import core.game.node.entity.player.Player;

/** Adapter: a dialogue action (the interpreter runs it on the next button). Not a port. */
public interface DialogueAction {
    void handle(Player player, int buttonId);
}
