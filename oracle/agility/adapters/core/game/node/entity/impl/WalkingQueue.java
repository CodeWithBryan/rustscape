package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
// updateRegion, reset and addPath are recorded; the queue's size is the case's declared "queue".
public class WalkingQueue {
    private final Entity entity;
    public WalkingQueue(Entity entity) { this.entity = entity; }
    public boolean updateRegion(Location location, Location destination, boolean forced) {
        oracle.W.emit("update_region", oracle.W.label(entity), oracle.W.loc(location), oracle.W.loc(destination), forced);
        return true;
    }
    public void reset() { oracle.W.emit("walk_reset"); }
    // addPath(x, y) passes the queue's own runDisabled: recorded on its own.
    public void addPath(int x, int y) { oracle.W.emit("add_path_own", x, y); }
    public void addPath(int x, int y, boolean runDisabled) { oracle.W.emit("add_path", x, y, runDisabled); }
    public List<Object> getQueue() {
        int size = oracle.W.number("queue");
        oracle.W.emit("queue_size", size);
        List<Object> queue = new ArrayList<>();
        for (int i = 0; i < size; i++) queue.add(i);
        return queue;
    }
}
