package core.game.world.map;

import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.build.DynamicRegion;
import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: regions by id (a copied region answers its own), scenery by tile, local entities by distance, teleport tiles. */
public final class RegionManager {
    public static Region forId(int id) {
        for (DynamicRegion r : W.regions) if (r.getId() == id) return r;
        return new Region(id >> 8, id & 0xFF);
    }
    public static Scenery getObject(Location l) { return W.objectAt(l); }
    public static List<Player> getLocalPlayers(Location l, int distance) {
        List<Player> list = new ArrayList<>();
        for (Player p : W.players) if (p.isActive() && W.within(l, p.getLocation(), distance)) list.add(p);
        return list;
    }
    public static List<NPC> getLocalNPCs(Location l, int distance) {
        List<NPC> list = new ArrayList<>();
        for (NPC n : W.npcs) if (n.isActive() && W.within(l, n.getLocation(), distance)) list.add(n);
        return list;
    }
    public static boolean isTeleportPermitted(Location l) { return !W.blocked.contains(l); }
    public static int getClippingFlag(int z, int x, int y) { return 0; }
}
