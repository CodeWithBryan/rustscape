package core.game.world.map.zone;

import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the zone's constructor and register are recorded; interact's default is MapZone's false. */
public abstract class MapZone {
    private final String name;

    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) {
        this.name = name;
        String[] names = new String[restrictions.length];
        for (int i = 0; i < restrictions.length; i++) names[i] = restrictions[i].name();
        W.emit("zone", name, overlappable, W.strings(names));
    }

    public String getName() {
        return name;
    }

    public void register(ZoneBorders b) {
        W.emit("zone_register", b.southWestX, b.southWestY, b.northEastX, b.northEastY);
    }

    public boolean interact(Entity e, Node target, Option option) {
        W.emit("super_interact", target.getId());
        return false;
    }

    public abstract void configure();
}
