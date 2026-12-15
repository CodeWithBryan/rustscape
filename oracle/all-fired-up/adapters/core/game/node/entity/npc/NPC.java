package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: an NPC by id ("npc:<id>"); getShownNPC records and answers the NPC itself. */
public class NPC extends Entity {
    private final int id;
    public NPC(int id) {
        super("npc:" + id, null);
        this.id = id;
    }
    @Override public int getId() { return id; }
    public int getOriginalId() { return id; }
    public NPC getShownNPC(core.game.node.entity.player.Player player) {
        W.emit("shownNpc", name);
        return this;
    }
}
