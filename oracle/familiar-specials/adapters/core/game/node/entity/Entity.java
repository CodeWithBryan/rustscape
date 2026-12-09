package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.skill.Skills;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
// The entity members the familiar classes call; each records one event named after the native specials::Host method.
public abstract class Entity extends Node {
    public boolean faceTemporary(Entity entity, int ticks) { W.emit("face_temporary", key, W.key(entity), null, ticks); return true; }
    public boolean faceTemporary(Entity entity, Entity reset, int ticks) { W.emit("face_temporary", key, W.key(entity), W.key(reset), ticks); return true; }
    public boolean visualize(Animation animation, Graphics graphics) { W.emit("visualize", key, W.anim(animation), W.gfx(graphics)); return true; }
    public boolean animate(Animation animation) { W.emit("animate", key, W.anim(animation)); return true; }
    public boolean animate(Animation animation, int delay) { W.emit("animate_delayed", key, W.anim(animation), delay); return true; }
    public boolean graphics(Graphics graphics) { W.emit("graphics", key, W.gfx(graphics), 0); return true; }
    public boolean graphics(Graphics graphics, int delay) { W.emit("graphics", key, W.gfx(graphics), delay); return true; }
    public final Skills skills = new Skills(this);
    public Skills getSkills() { return skills; }
    public ImpactHandler getImpactHandler() { return new ImpactHandler(this); }
    public core.game.node.entity.combat.Properties getProperties() { return new core.game.node.entity.combat.Properties(this); }
    public void faceLocation(core.game.world.map.Location l) { W.emit("face_location", key, l.getX(), l.getY(), l.getZ()); }
    public boolean isPoisonImmune() { return false; }
    public void lock() { W.emit("lock_indefinitely", key); }
    public void unlock() { W.emit("unlock", key); }
    public boolean sendChat(String text) { W.emit("send_chat", key, text); return true; }
    public void onAttack(Entity target) { }
    public core.game.node.entity.player.Player asPlayer() { return (core.game.node.entity.player.Player) this; }
    public void moveStep() { W.emit("move_step", key); }
    public ZoneMonitor getZoneMonitor() { return new ZoneMonitor(this); }
    // isInZone(name): recorded; true for the names the case lists in "zones".
    public static final class ZoneMonitor {
        private final Entity e;
        ZoneMonitor(Entity e) { this.e = e; }
        public boolean isInZone(String name) {
            W.emit("in_zone", e.key, name);
            Object v = W.state.get("zones");
            return v != null && ((org.json.simple.JSONArray) v).contains(name);
        }
    }
    public core.game.node.entity.impl.PulseManager getPulseManager() { return new core.game.node.entity.impl.PulseManager(key); }
    public void lock(int ticks) { W.emit("lock", key, ticks); }
    public boolean inCombat() { W.emit("in_combat", key); return W.flag("inCombat"); }
}
