package core.game.dialogue;

import core.game.node.entity.player.Player;

/** Adapter: DialoguePlugin's player and stage fields; end() is recorded. */
public abstract class DialoguePlugin implements core.plugin.Plugin<Player> {
    protected Player player;
    public int stage;
    public DialoguePlugin() {}
    public DialoguePlugin(Player player) { this.player = player; }
    public void end() { oracle.W.emit("end"); }
    @Override public DialoguePlugin newInstance(Player player) { return null; }
    public boolean open(Object... args) { return false; }
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
}
