package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.equipment.Weapon;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
public class BattleState {
    private CombatStyle style; private Weapon weapon; private Entity victim;
    public BattleState(Entity entity, Entity victim) { W.emit("battle_state", W.key(entity), W.key(victim)); }
    private BattleState() { }
    /** The case's declared "battle" (style, weapon [id, name], victim key) for adjustPlayerBattle. */
    public static BattleState declared() {
        BattleState s = new BattleState();
        JSONObject b = (JSONObject) W.state.get("battle");
        if (b.get("style") != null) s.style = CombatStyle.valueOf((String) b.get("style"));
        JSONArray w = (JSONArray) b.get("weapon");
        if (w != null) s.weapon = new Weapon(((Number) w.get(0)).intValue(), (String) w.get(1));
        if (b.get("victim") != null) s.victim = (Entity) W.nodes.get((String) b.get("victim"));
        return s;
    }
    public CombatStyle getStyle() { return style; }
    public Weapon getWeapon() { return weapon; }
    public Entity getVictim() { return victim; }
    public void setEstimatedHit(int hit) { W.emit("set_estimated_hit", hit); }
    public void setMaximumHit(int max) { W.emit("set_maximum_hit", max); }
    public void setStyle(CombatStyle style) { W.emit("set_style", style == null ? null : style.name()); }
    public void setTargets(BattleState[] targets) { W.emit("set_targets", targets.length, targets[0] == swing); }
    /** The state the driver passes to a handler's swing (unrecorded). */
    public static BattleState swing;
    public static BattleState swingState() { swing = new BattleState(); return swing; }
}
