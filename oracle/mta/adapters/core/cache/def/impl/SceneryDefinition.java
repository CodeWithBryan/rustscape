package core.cache.def.impl;
public final class SceneryDefinition {
    private final int id; private SceneryDefinition(int id) { this.id = id; }
    public static SceneryDefinition forId(int id) { return new SceneryDefinition(id); }
    public Handlers getHandlers() { return new Handlers("scenery", id); }
}
