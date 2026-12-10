package core.game.node.scenery;
import core.game.node.Node;
import oracle.W;
/**
 * Adapter: a scenery node of an id with the case's declared activity and charge. transform(id) makes the node of
 * that id at the same place (recorded); setActive and setCharge are recorded.
 */
public class Scenery extends Node {
    private final int id;
    private boolean active;
    private int charge;
    public Scenery(int id, boolean active, int charge) { this.id = id; this.active = active; this.charge = charge; }
    @Override public int getId() { return id; }
    @Override public boolean isActive() { W.emit("isActive", id); return active; }
    public void setActive(boolean active) { W.emit("setActive", id, active); this.active = active; }
    public int getCharge() { W.emit("getCharge", id); return charge; }
    public void setCharge(int charge) { W.emit("setCharge", id, charge); this.charge = charge; }
    public Scenery transform(int id) { W.emit("transform", this.id, id); return new Scenery(id, true, 1000); }
}
