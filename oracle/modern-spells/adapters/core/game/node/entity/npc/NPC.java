package core.game.node.entity.npc;
import oracle.W;
/** Adapter: an NPC of an id; the lunar Monster Examine's reads are recorded and answered by the case's "npc". */
public final class NPC extends core.game.node.entity.Entity {
    private final int id;
    private final core.game.world.map.Location at;
    public NPC(int id) { this.id = id; this.at = null; }
    /** NPC(id, location): NPCContactInterface's contact, kept with its location. */
    public NPC(int id, core.game.world.map.Location at) { this.id = id; this.at = at; }
    @Override public int getId() { return id; }
    private static org.json.simple.JSONObject spec() { return W.object("npc"); }
    @Override public core.game.world.map.Location getLocation() { return at != null ? at : core.game.world.map.Location.of(spec().get("at")); }
    public Definition getDefinition() { return new Definition(); }
    public boolean isPoisonImmune() { W.emit("poisonImmune"); return Boolean.TRUE.equals(spec().get("poisonImmune")); }
    public Swing getSwingHandler(boolean b) { return new Swing(); }
    public static final class Swing {
        public int calculateHit(core.game.node.entity.Entity e, core.game.node.entity.Entity v, double m) { W.emit("npcMaxHit"); return ((Number) spec().get("maxHit")).intValue(); }
    }
    public static final class Definition {
        public String getName() { W.emit("npcName"); return (String) spec().get("name"); }
        public int getCombatLevel() { W.emit("npcCombatLevel"); return ((Number) spec().get("level")).intValue(); }
        public java.util.Map<String, Object> getHandlers() {
            return new java.util.HashMap<String, Object>() {
                @Override public Object get(Object key) { W.emit("npcLifepoints"); return spec().get("lifepoints"); }
            };
        }
    }
}
