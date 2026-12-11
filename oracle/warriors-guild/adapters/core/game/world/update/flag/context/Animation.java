package core.game.world.update.flag.context;
import core.game.node.scenery.Scenery;
/** Adapter: the id and the object of an object animation. */
public final class Animation {
    private final int id;
    private Scenery object;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
    public void setObject(Scenery object) { this.object = object; }
    public Scenery getObject() { return object; }
}
