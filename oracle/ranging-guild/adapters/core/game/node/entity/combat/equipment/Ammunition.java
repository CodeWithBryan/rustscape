package core.game.node.entity.combat.equipment;
import core.game.node.entity.impl.Projectile;
import oracle.W;
/** Adapter: an ammunition's projectile, recorded with the ammunition id. */
public final class Ammunition {
    private final int id;
    private Ammunition(int id) { this.id = id; }
    public static Ammunition get(int id) { W.emit("ammunition", id); return new Ammunition(id); }
    public Projectile getProjectile() { return new Projectile(id); }
}
