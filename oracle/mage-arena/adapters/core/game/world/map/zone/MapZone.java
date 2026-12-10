package core.game.world.map.zone;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import oracle.W;

/** Adapter: the name and restrictions are recorded at register; the base hooks answer true. */
public abstract class MapZone {
    private final String name;
    private final boolean overlappable;
    private final ZoneRestriction[] restrictions;
    protected MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) {
        this.name = name; this.overlappable = overlappable; this.restrictions = restrictions;
    }
    public abstract void configure();
    public void register(ZoneBorders b) {
        W.emit("border", name, overlappable, restrictions.length == 0 ? null : restrictions[0].name(), b.southWestX, b.southWestY, b.northEastX, b.northEastY);
    }
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public boolean continueAttack(Entity e, Node target, CombatStyle style, boolean message) { return true; }
}
