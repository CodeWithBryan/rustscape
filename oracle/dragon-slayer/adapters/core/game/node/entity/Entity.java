package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.combat.CombatSwingHandler;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/**
 * Adapter: an entity of the recording world; its visual calls, locks, faces and the base class members the NPC
 * classes call through super (init, finalizeDeath, handleTickActions, isAttackable: answered from the case's
 * "attackable", default true) recorded with who made them. The direction is kept (setDirection, getDirection).
 */
public abstract class Entity extends Node {
    public abstract Object who();
    private Direction direction = Direction.SOUTH;
    public boolean animate(Animation animation) { W.emit("animate", who(), animation.getId()); return true; }
    public void faceLocation(Location location) { W.emit("faceLocation", who(), W.loc(location)); }
    public void face(Entity entity) { W.emit("face", who(), entity.who()); }
    public void sendChat(String text) { W.emit("sendChat", who(), text); }
    public void lock() { W.emit("lock", who()); }
    public void lock(int ticks) { W.emit("lock", who(), ticks); }
    public void unlock() { W.emit("unlock", who()); }
    public Direction getDirection() { return direction; }
    /** The driver's: the declared spawn direction, unrecorded. */
    public void declareDirection(Direction direction) { this.direction = direction; }
    public void setDirection(Direction direction) { W.emit("setDirection", who(), direction.name()); this.direction = direction; }
    public void init() { W.emit("superInit", who()); }
    public void finalizeDeath(Entity killer) { W.emit("superFinalizeDeath", who(), killer == null ? null : killer.who()); }
    public void handleTickActions() { W.emit("superTickActions", who()); }
    public void commenceDeath(Entity killer) { W.emit("superCommenceDeath", who()); }
    public boolean isAttackable(Entity entity, CombatStyle style, boolean message) {
        W.emit("superAttackable", who(), entity.who(), style == null ? null : style.name(), message);
        Object a = W.state.get("attackable");
        return a == null || Boolean.TRUE.equals(a);
    }
    public CombatSwingHandler getSwingHandler(boolean swing) { throw new IllegalStateException("not modelled"); }
    public int getDragonfireProtection(boolean fire) { return 0; }
    public WalkingQueue getWalkingQueue() { throw new IllegalStateException("not modelled"); }
    public static final class WalkingQueue { public void reset() { } }
    private final Properties properties = new Properties();
    public Properties getProperties() { return properties; }
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills(this);
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    public <T extends core.game.event.Event> void hook(Class<T> event, core.game.event.EventHook<T> hook) { W.emit("hook", who(), event.getSimpleName()); }
    public void unhook(core.game.event.EventHook<?> hook) { W.emit("unhook", who()); }
    /** The combat pulse: attack recorded, isAttacking answered from the case's "attacking". */
    public final class Properties {
        private final CombatPulse combat = new CombatPulse();
        public CombatPulse getCombatPulse() { return combat; }
    }
    public final class CombatPulse {
        public void attack(Node victim) { W.emit("attack", who(), victim instanceof Entity ? ((Entity) victim).who() : victim.getId()); }
        public boolean isAttacking() { W.emit("isAttacking", who()); return Boolean.TRUE.equals(W.state.get("attacking")); }
    }
}
