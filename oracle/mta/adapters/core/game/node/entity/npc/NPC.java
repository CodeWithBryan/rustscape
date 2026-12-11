package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a named NPC; found ones are declared, created ones are "c1", "c2", ... */
public class NPC extends Entity {
    public final String tag; private boolean walks;
    public NPC(String tag, int id, Location l) { super(id, l); this.tag = tag; }
    public static NPC create(int id, Location l) { NPC n = new NPC("c" + (++W.npcs), id, l); return n; }
    public void setWalks(boolean walks) { this.walks = walks; }
    public void init() { W.emit("npcCreate", tag, id, location.getX(), location.getY(), location.getZ(), walks); }
    public void clear() { W.emit("npcClear", tag); }
    public void sendChat(String text) { W.emit("npcChat", tag, text); }
}
