package core.game.node.entity.impl;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: what was created, recorded when it is sent. */
public final class Projectile {
    private final JSONArray what = new JSONArray();
    @SuppressWarnings("unchecked")
    public static Projectile create(Entity source, Entity victim, int id) {
        Projectile p = new Projectile();
        p.what.add("entities"); p.what.add(id);
        return p;
    }
    @SuppressWarnings("unchecked")
    public static Projectile create(Location start, Location destination, int id, int startHeight, int endHeight, int startDelay, int speed, int angle, int distance) {
        Projectile p = new Projectile();
        p.what.add("locations"); p.what.add(start.json()); p.what.add(destination.json()); p.what.add(id);
        for (int n : new int[] { startHeight, endHeight, startDelay, speed, angle, distance }) p.what.add(n);
        return p;
    }
    public void send() { W.emit("projectile", what); }
}
