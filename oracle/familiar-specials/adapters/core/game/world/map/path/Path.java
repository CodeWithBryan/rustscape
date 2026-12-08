package core.game.world.map.path;
import core.game.node.entity.Entity;
import oracle.W;
public class Path {
    private final int[] to;
    Path(int[] to) { this.to = to; }
    public void walk(Entity entity) { W.emit("walk", W.key(entity), to[0], to[1], to[2]); }
}
