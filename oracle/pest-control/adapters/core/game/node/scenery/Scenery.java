package core.game.node.scenery;

import core.game.node.Node;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: a scenery value (equal by id, location, rotation and type, as the original's equals); active while the world holds an equal one. */
public class Scenery extends Node {
    private final int id, type, rotation;
    public Scenery(int id, Location location, int type, int rotation) { this.id = id; this.location = location; this.type = type; this.rotation = rotation; }
    @Override public int getId() { return id; }
    public int getType() { return type; }
    public int getRotation() { return rotation; }
    /** Gates (14233 to 14248) are named "Gate", barricades (14225 to 14232) "Barricade". */
    @Override public String getName() {
        if (id >= 14233 && id <= 14248) return "Gate";
        if (id >= 14225 && id <= 14232) return "Barricade";
        return "Scenery " + id;
    }
    @Override public boolean isActive() { return W.objects.contains(this); }
    public Scenery transform(int id, int rotation, int type) { return new Scenery(id, location, type, rotation); }
    @Override public boolean equals(Object obj) {
        if (obj == null || !(obj instanceof Scenery)) return false;
        Scenery other = (Scenery) obj;
        return other.id == id && other.location.equals(location) && rotation == other.rotation && other.type == type;
    }
    @Override public int hashCode() { return id * 31 + location.hashCode(); }
}
