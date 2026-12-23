package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/**
 * Adapter: an NPC of the case (its index in the state's "npcs", -1 for one the driver constructs), its id and
 * location; transform, setInvisible and the combat pulse's attack are recorded.
 */
public class NPC extends Entity {
    public final int index;
    private int id;
    public NPC(int index, int id, Location location) { this.index = index; this.id = id; this.location = location; }
    @SuppressWarnings("unchecked")
    @Override public Object who() { JSONArray a = new JSONArray(); a.add("npc"); a.add(index); return a; }
    @Override public int getId() { return id; }
    public void transform(int id) { W.emit("transform", who(), id); this.id = id; }
    public void setInvisible(boolean invisible) { W.emit("setInvisible", who(), invisible); }
    private final Properties properties = new Properties();
    public Properties getProperties() { return properties; }
    public final class Properties {
        private final CombatPulse combat = new CombatPulse();
        public CombatPulse getCombatPulse() { return combat; }
    }
    public final class CombatPulse {
        public void attack(Player victim) { W.emit("attack", who(), victim.index); }
    }
}
