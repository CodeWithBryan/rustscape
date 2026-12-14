package core.game.node.entity.npc;

import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an NPC named by its creation serial ("npc" + n); one with a location records its creation. */
public class NPC extends Entity {
    public NPC(int id, Location location) {
        super("npc" + W.npcList.size(), id, location);
        W.npcList.add(this);
        if (location != null) W.emit("newNpc", name, id, W.loc(location));
    }
    public void setWalks(boolean walks) { W.emit("walks", name, walks); }
    public void setRespawn(boolean respawn) { W.emit("respawn", name, respawn); }
    public boolean openShop(Player player) { W.emit("openShop", name, player.name); return true; }
    public NPC transform(int id) { W.emit("transform", name, id); this.id = id; return this; }
}
