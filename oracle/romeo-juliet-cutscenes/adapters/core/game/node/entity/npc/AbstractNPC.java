package core.game.node.entity.npc;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
/** Adapter: the constructors, construct, getIds, isHidden (NPC's: false), init and tick (recorded). */
public abstract class AbstractNPC extends NPC {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public boolean isHidden(Player player) { return false; }
    public void tick() { oracle.W.emit("npcTick", oracle.W.label(this)); }
}
