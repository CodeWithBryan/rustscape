package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: run(entity, destination).setDirection(direction) recorded at setDirection. */
public final class ForceMovement {
    private final Entity e;
    private final Location to;
    private ForceMovement(Entity e, Location to) { this.e = e; this.to = to; }
    public static ForceMovement run(Entity e, Location destination) { return new ForceMovement(e, destination); }
    public void setDirection(Direction d) { W.emit("forceMovement", W.entity(e), to.json(), d.name()); }
}
