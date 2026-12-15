package core.game.node.entity.npc;

import core.game.node.Node;
import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the case's NPC (its id), recording openShop and getId. */
public class NPC extends Node {
    private final int id;
    public NPC(int id) { this.id = id; }
    @Override public int getId() { W.emit("npcId"); return id; }
    public void openShop(Player player) { W.emit("openShop"); }
}
