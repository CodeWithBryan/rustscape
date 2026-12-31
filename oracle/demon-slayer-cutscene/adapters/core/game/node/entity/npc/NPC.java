package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Direction;
import core.game.world.map.Location;
/** Adapter: NPC.create's body (AbstractNPC.forId's class constructs, else a plain NPC) is the original's, with the
 * creation recorded; init, setWalks, transform, reTransform, clear, moveStep, setRespawn, setRespawnTick, tick and
 * finalizeDeath are recorded. An NPC made at a location takes the next serial (its label "npc:<id>#<serial>";
 * transform changes the id) and stands where it was made. */
public class NPC extends Entity {
    private int id;
    private final int original;
    private final Location location;
    public final int serial;
    public NPC(int id, Location location) {
        this.id = id;
        this.original = id;
        this.location = location;
        this.serial = location == null ? 0 : ++oracle.W.serial;
    }
    public static NPC create(int id, Location location, Direction direction, Object... objects) {
        oracle.W.emit("npcCreate", id, oracle.W.label(location));
        NPC n = AbstractNPC.forId(id);

        if (n != null) {
            n = ((AbstractNPC) n).construct(id, location, objects);
        }
        if (n == null) {
            n = new NPC(id, location);
        }
        return n;
    }
    public static NPC create(int id, Location location, Object... objects) {
        return create(id, location, Direction.SOUTH, objects);
    }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public void init() { oracle.W.emit("npcInit", oracle.W.label(this)); }
    public void tick() { oracle.W.emit("npcTick", oracle.W.label(this)); }
    public void setWalks(boolean walks) { oracle.W.emit("setWalks", oracle.W.label(this), walks); }
    public void transform(int id) { oracle.W.emit("transform", oracle.W.label(this), id); this.id = id; }
    public void reTransform() { oracle.W.emit("reTransform", oracle.W.label(this)); this.id = original; }
    public void clear() { oracle.W.emit("npcClear", oracle.W.label(this)); }
    public void moveStep() { oracle.W.emit("moveStep", oracle.W.label(this)); }
    public void setRespawn(boolean respawn) { oracle.W.emit("setRespawn", oracle.W.label(this), respawn); }
    public void setRespawnTick(int tick) { oracle.W.emit("setRespawnTick", oracle.W.label(this), tick); }
    public void finalizeDeath(Entity killer) { oracle.W.emit("npcFinalizeDeath", oracle.W.label(this), oracle.W.label(killer)); }
    public Skills getSkills() { return new Skills(this); }
    public int getWalkRadius() { return 0; }
}
