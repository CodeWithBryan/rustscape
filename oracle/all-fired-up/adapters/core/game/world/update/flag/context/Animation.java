package core.game.world.update.flag.context;

/** Adapter: an animation id; getDuration answers the case's declared "durations" (by id; 1 when absent, as with no definition). */
public class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public int getId() { return id; }
    public int getDuration() {
        Object d = oracle.W.state.get("durations");
        Object v = d == null ? null : ((org.json.simple.JSONObject) d).get(Integer.toString(id));
        return v == null ? 1 : ((Number) v).intValue();
    }
}
