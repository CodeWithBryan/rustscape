package core.cache.def.impl;
import oracle.W;
/** Adapter: getVarbitID, recorded and answered from the case's "varbits" (-1 when absent, as the cache's default). */
public final class SceneryDefinition {
    private final int id;
    public SceneryDefinition(int id) { this.id = id; }
    public int getVarbitID() {
        W.emit("varbitId", id);
        return W.lookup("varbits", id, -1);
    }
}
