package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
// getProperties().getCombatPulse().setNextAttack(ticks).
public class Properties {
    private final Entity entity;
    public Properties(Entity entity) { this.entity = entity; }
    public void setTeleportLocation(core.game.world.map.Location l) { W.emit("set_teleport_location", entity.key, l.getX(), l.getY(), l.getZ()); }
    public Pulse getCombatPulse() { return new Pulse(); }
    public core.game.world.update.flag.context.Animation getAttackAnimation() {
        W.emit("attack_animation", entity.key);
        return core.game.world.update.flag.context.Animation.create(W.number("attackAnim", 0));
    }
    public int[] getBonuses() {
        W.emit("bonuses", entity.key);
        org.json.simple.JSONArray b = (org.json.simple.JSONArray) W.state.get("bonuses");
        int[] out = new int[b.size()];
        for (int i = 0; i < out.length; i++) out[i] = ((Number) b.get(i)).intValue();
        return out;
    }
    public final class Pulse {
        public void setNextAttack(int ticks) { W.emit("next_attack", entity.key, ticks); }
        public void attack(Entity target) { W.emit("combat_attack", entity.key, W.key(target)); }
        public boolean isAttacking() { W.emit("is_attacking", entity.key); return W.flag("attacking"); }
        public int getNextAttack() { W.emit("next_attack_tick", entity.key); return W.number("nextAttack", 0); }
    }
}
