package core.game.world.map.path;
import core.game.node.entity.Entity;
import oracle.W;
public final class Path {
    public void walk(Entity entity) { W.emit("walk", "@" + entity.key); }
}
