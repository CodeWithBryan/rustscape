package core.game.interaction;
import core.game.node.item.GroundItem;
import core.game.world.map.Location;
/** Adapter: the Ahab beer's one ground item (the pinned id and location). */
public enum SpecialGroundItems {
    AHAB_BEER(1917, new Location(3049, 3257, 0));
    private final GroundItem item;
    SpecialGroundItems(int id, Location location) { item = new GroundItem(id, 1, 1000, location); }
    public GroundItem asGroundItem() { return item; }
}
