package core.cache.def;
import oracle.W;
/** Adapter: a definition's handler map; a put records the kind, id and key. */
public abstract class Definition<T> {
    private final String kind;
    protected final int id;
    protected Definition(String kind, int id) { this.kind = kind; this.id = id; }
    public java.util.Map<String, Object> getHandlers() {
        return new java.util.HashMap<String, Object>() {
            @Override public Object put(String key, Object value) {
                W.register(kind, key, id, value.getClass().getName());
                return null;
            }
        };
    }
}
