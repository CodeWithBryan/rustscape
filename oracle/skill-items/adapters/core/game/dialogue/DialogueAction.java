package core.game.dialogue;

import core.game.node.entity.player.Player;

/** Adapter: the original's interface (a dialogue click). */
public interface DialogueAction {
    public void handle(Player player, int buttonId);
}
