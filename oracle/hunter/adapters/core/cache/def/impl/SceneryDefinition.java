package core.cache.def.impl;
import oracle.W;
/** Adapter: a scenery's declared name. */
public class SceneryDefinition {
    private final int id;
    private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public String getName() { W.emit("sceneryName", id); return W.name("sceneryNames", id); }
}
