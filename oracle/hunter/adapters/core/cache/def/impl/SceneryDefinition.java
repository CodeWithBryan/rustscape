package core.cache.def.impl;
import oracle.W;
/** Adapter: a scenery's declared name and its handler map. */
public class SceneryDefinition extends core.cache.def.Definition<Object> {
    private SceneryDefinition(int id) { super("scenery", id); }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public String getName() { W.emit("sceneryName", id); return W.name("sceneryNames", id); }
}
