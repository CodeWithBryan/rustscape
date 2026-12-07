package core.game.node;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a node of a case. The centre and face locations of a target are the case's declared ones (recorded reads). */
public abstract class Node {
    public abstract int getId();
    public String getName() { return "node"; }
    public Location getLocation() { return null; }
    public Item asItem() { return (Item) this; }
    public Location getCenterLocation() { W.emit("centerLocation"); return Location.of(W.object("target").get("center")); }
    public Location getFaceLocation(Location from) { W.emit("nodeFaceLocation", from.json()); return Location.of(W.object("target").get("face")); }
}
