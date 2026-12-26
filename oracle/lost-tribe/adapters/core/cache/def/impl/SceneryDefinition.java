package core.cache.def.impl;

/** Adapter: SceneryDefinition.forId(id).getHandlers(). Not a port. */
public class SceneryDefinition {
    private final Handlers handlers;
    SceneryDefinition(int id) { handlers = new Handlers("scenery", id); }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public java.util.Map<String, Object> getHandlers() { return handlers; }
}
