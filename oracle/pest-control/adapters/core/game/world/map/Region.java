package core.game.world.map;

import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: a 64 by 64 map square: its players (the world's declared order) and NPCs (creation order, active) by location. */
public class Region {
    protected final int x, y;
    public boolean active = true;
    public boolean isActive() { return active; }
    public Region(int x, int y) { this.x = x; this.y = y; }
    public int getId() { return x << 8 | y; }
    public int getRegionId() { return getId(); }
    public List<Player> assemblePlayerList(int z) {
        List<Player> list = new ArrayList<>();
        for (Player p : W.players) if (W.inSquare(p.getLocation(), x, y)) list.add(p);
        return list;
    }
    public List<NPC> assembleNpcList(int z) {
        List<NPC> list = new ArrayList<>();
        for (NPC n : W.npcs) if (n.isActive() && W.inSquare(n.getLocation(), x, y)) list.add(n);
        return list;
    }
}
