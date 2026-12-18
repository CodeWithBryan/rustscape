package core.cache.def.impl;

import oracle.W;

/** Adapter: getConfigFile() is recorded and answered from the case's "config_files" by scenery id (else null). */
public class SceneryDefinition {
    private final int id;

    public SceneryDefinition(int id) {
        this.id = id;
    }

    public VarbitDefinition getConfigFile() {
        W.emit("config_file", id);
        Object all = W.state.get("config_files");
        Object v = all == null ? null : ((org.json.simple.JSONObject) all).get(Integer.toString(id));
        return v == null ? null : new VarbitDefinition(W.num(v));
    }
}
