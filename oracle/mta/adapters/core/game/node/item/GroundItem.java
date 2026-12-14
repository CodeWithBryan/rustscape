package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a named ground item ("g1", "g2", ...), its creation recorded. */
public class GroundItem extends Item {
    public final String tag; public boolean removed;
    public GroundItem(Item item, Location location, Player player) {
        super(item.getId(), item.getAmount());
        this.location = location; tag = "g" + (++W.grounds);
        W.emit("groundNew", tag, item.getId(), location.getX(), location.getY(), location.getZ(), player == null ? null : player.getName());
    }
    /** A declared ground item of an option (not created by the content). */
    public GroundItem(String tag, int id, Location location) { super(id, 1); this.location = location; this.tag = tag; }
    public boolean isRemoved() { return removed; }
    public void setDropper(Player p) { W.emit("setDropper", tag, p.getName()); }
    public boolean isAutoSpawn() { return false; }
    public boolean isRemainPrivate() { return false; }
    public void respawn() { }
}
