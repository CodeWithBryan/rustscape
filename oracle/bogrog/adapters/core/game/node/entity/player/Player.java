package core.game.node.entity.player;

import core.game.container.Container;
import core.game.node.Node;
import core.game.node.entity.skill.Skills;
import oracle.W;

/** Adapter: the player's skills, inventory and messages. */
public class Player extends Node {
    private final Skills skills = new Skills();
    private final Container inventory = new Container();
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public void sendMessage(String message) { W.emit("message", message); }
}
