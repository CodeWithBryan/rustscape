package core.cache.def.impl;

/** Adapter: Animation.getDuration's definition: the case's "durations" by id, else 1 (not recorded). */
public class AnimationDefinition {
    private final int id;

    private AnimationDefinition(int id) {
        this.id = id;
    }

    public static AnimationDefinition forId(int id) {
        return new AnimationDefinition(id);
    }

    public int getDurationTicks() {
        Object all = oracle.W.state.get("durations");
        Object v = all == null ? null : ((org.json.simple.JSONObject) all).get(Integer.toString(id));
        return v == null ? 1 : oracle.W.num(v);
    }
}
