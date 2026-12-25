package core.game.dialogue;

import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;

/** Adapter: a DialoguePlugin's player, npc and stage (the driver opens it as DialoguePlugin.open does). Not a port. */
public abstract class DialoguePlugin {
    protected Player player;
    public NPC npc;
    protected int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public Player getPlayer() { return player; }
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
}
