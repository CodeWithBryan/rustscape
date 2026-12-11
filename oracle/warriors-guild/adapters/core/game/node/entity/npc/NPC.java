package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: construction (with a serial), init, clear, the combat pulse and the base hooks recorded. */
public class NPC extends Entity {
    private static int serials;
    public final int serial;
    private final int id;
    public boolean attacking;
    private final Skills skills = new Skills(null);
    private final Properties properties = new Properties();
    public NPC(int id, Location location) {
        this.id = id;
        this.location = location;
        this.serial = serials++;
        W.emit("newNpc", serial, id, location.json());
        oracle.Oracle.npcs.add(this);
    }
    @Override public int getId() { return id; }
    public void init() { W.emit("npcInit", serial); active = true; }
    public void clear() { W.emit("npcClear", serial); active = false; }
    public boolean animate(Animation animation) { W.emit("npcAnimate", serial, animation.getId()); return true; }
    public void sendChat(String text) { W.emit("npcChat", serial, text); }
    public Skills getSkills() { return skills; }
    public Properties getProperties() { return properties; }
    public void handleTickActions() {}
    public void onImpact(Entity entity, BattleState state) { W.emit("npcOnImpact", serial, W.entity(entity)); }
    public boolean isAttackable(Entity entity, CombatStyle style, boolean message) {
        Object answer = W.state.get("attackable");
        boolean out = answer == null || Boolean.TRUE.equals(answer);
        W.emit("npcAttackable", serial, W.entity(entity), out);
        return out;
    }
    public void finalizeDeath(Entity killer) {}
    public final class Properties {
        private final CombatPulse pulse = new CombatPulse();
        public CombatPulse getCombatPulse() { return pulse; }
    }
    public final class CombatPulse {
        public void attack(Entity target) { W.emit("npcAttack", serial, W.entity(target)); attacking = true; }
        public boolean isAttacking() { return attacking; }
        public void stop() { W.emit("npcStopCombat", serial); attacking = false; }
    }
}
