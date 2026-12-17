package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.impl.PulseManager;
import core.game.world.map.Location;

/** An entity: its case key, declared location and pulse manager. */
public class Entity implements Node {
    public final String key;
    public Location oracleLocation;
    public final PulseManager pulseManager = new PulseManager();
    public Entity(String key) { this.key = key; }
    public Location getLocation() {
        oracle.W.emit("location", key);
        return oracleLocation;
    }
    public PulseManager getPulseManager() { return pulseManager; }
}
