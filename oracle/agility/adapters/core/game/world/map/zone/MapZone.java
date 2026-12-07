package core.game.world.map.zone;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
// A map zone of the case: its name; setUid and register are recorded. MapZone.enter of a player and move are the
// original's (true, nothing else).
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable) { this.name = name; }
    public String getName() { return name; }
    public void setUid(int uid) { oracle.W.emit("zone_uid", uid); }
    public void register(ZoneBorders borders) { oracle.W.emit("zone_register", borders.describe()); }
    public boolean enter(Entity e) { return true; }
    public boolean move(Entity e, Location from, Location to) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public boolean interact(Entity e, core.game.node.Node target, core.game.interaction.Option option) { return false; }
    public void locationUpdate(Entity e, Location last) {}
    public void registerRegion(int regionId) { oracle.W.emit("zone_region", regionId); }
    public abstract Object fireEvent(String identifier, Object... args);
    public abstract void configure();
}
