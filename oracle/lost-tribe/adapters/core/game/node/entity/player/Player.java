package core.game.node.entity.player;

import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;

/** Adapter: the case's player ("player"): its members, each recorded, answered from the declared state. Not a port. */
public class Player extends core.game.node.entity.Entity {
    public Player() {
        JSONArray at = (JSONArray) W.get("location");
        location = at == null ? new Location(3222, 3218, 0)
            : new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public static final class Interfaces { public void open(core.game.component.Component c) { W.emit("open", c.id); W.component = c; } public void close(core.game.component.Component c) { W.emit("close", c.id); } }
    public static final class Quest { public int getStage(Player p) { W.emit("stage"); return W.stage; } public void setStage(Player p, int s) { W.emit("setStage", s); W.stage = s; } public void finish(Player p) { W.emit("finish"); } }
    public static final class Repository { public Quest getQuest(content.data.Quests q) { return new Quest(); } }
    public static final class Interpreter {
        public Object sendDialogue(String... l) { W.emit("dialogue", W.strs(l)); return null; }
        public Object sendItemMessage(int id, String... l) { W.emit("itemMessage", id, W.strs(l)); return null; }
        public Object sendDialogues(core.game.node.entity.Entity e, core.game.dialogue.FacialExpression x, String... l) { W.emit("says", W.name(e), x == null ? null : x.name(), W.strs(l)); return null; }
        public Object sendDialogues(int npc, core.game.dialogue.FacialExpression x, String... l) { W.emit("npcSays", npc, x == null ? null : x.name(), W.strs(l)); return null; }
        public boolean open(int id, Object... args) { W.emit("openDialogue", id, W.name(args[0]), args[1]); return true; }
    }
    public static final class Queue { public void reset() { W.emit("walkReset"); } public boolean addPath(int x, int y, boolean run) { W.emit("addPath", x, y, run); return true; } }
    public static final class Animator {
        public boolean animate(core.game.world.update.flag.context.Animation a) { W.emit("animate", a.getId(), null); return true; }
        public boolean animate(core.game.world.update.flag.context.Animation a, core.game.world.update.flag.context.Graphics g) { W.emit("animate", a.getId(), g == null ? null : W.list(g.id, g.height, g.delay)); return true; }
        public void reset() { W.emit("animReset"); }
    }
    public static final class Properties { public Stub getCombatPulse() { throw new UnsupportedOperationException("getCombatPulse"); } public Location getTeleportLocation() { return null; } public void setTeleportLocation(Location l) { W.emit("teleport", W.loc(l)); } }
    public static final class Dispatch {
        public void sendInterfaceConfig(int i, int c, boolean h) { W.emit("config", i, c, h); }
        public void sendModelOnInterface(int m, int i, int c, int z) { W.emit("model", m, i, c, z); }
        public void sendMessage(String s) { throw new UnsupportedOperationException("sendMessage"); }
        public void sendGraphic(int g) { throw new UnsupportedOperationException("sendGraphic"); }
        public void sendAnimation(int a) { throw new UnsupportedOperationException("sendAnimation"); }
    }
    public static final class Settings { public boolean isRunToggled() { W.emit("runToggled"); return W.flag("run"); } public void toggleRun() { W.emit("toggleRun"); } }
    public static final class Locks { public void lock(String key, int ticks) { W.emit("lockKey", key, ticks); } public void lock(int ticks) { throw new UnsupportedOperationException("lock(ticks)"); } public boolean isLocked(String k) { throw new UnsupportedOperationException("isLocked"); } }
    public core.game.container.Container getInventory() { return new core.game.container.Container("inventory"); }
    public core.game.container.Container getBank() { return new core.game.container.Container("bank"); }
    public core.game.container.Container getEquipment() { return new core.game.container.Container("equipment"); }
    public Interfaces getInterfaceManager() { return new Interfaces(); }
    public Repository getQuestRepository() { return new Repository(); }
    public Interpreter getDialogueInterpreter() { return new Interpreter(); }
    public Queue getWalkingQueue() { return new Queue(); }
    public Animator getAnimator() { return new Animator(); }
    public Properties getProperties() { return new Properties(); }
    public Dispatch getPacketDispatch() { return new Dispatch(); }
    public Settings getSettings() { return new Settings(); }
    public Locks getLocks() { return new Locks(); }
    public core.game.node.entity.skill.Skills getSkills() { return new core.game.node.entity.skill.Skills(); }
    public core.game.node.entity.combat.ImpactHandler getImpactHandler() { return new core.game.node.entity.combat.ImpactHandler(); }
    public String getUsername() { W.emit("username"); Object n = W.get("username"); return n == null ? "Player" : (String) n; }
    public void sendMessage(String s) { W.emit("message", s); }
    public boolean lock() { W.emit("lock"); return true; }
    public void lock(int ticks) { throw new UnsupportedOperationException("lock(ticks)"); }
    public boolean unlock() { W.emit("unlock"); return true; }
    public void faceLocation(Location l) { W.emit("faceLocation", W.loc(l)); }
    public void setAttribute(String k, Object v) { W.emit("setAttribute", k, v); W.attributes.put(W.strip(k), v); }
    @SuppressWarnings("unchecked") public <T> T getAttribute(String k, T fail) { W.emit("getAttribute", k); Object v = W.attributes.get(W.strip(k)); return v == null ? fail : (T) v; }
    public void removeAttribute(String k) { W.emit("removeAttribute", k); W.attributes.remove(W.strip(k)); }
    /** Compile-only: the members Emotes' other overrides and its handle call (never run here). */
    public static final class Stub {
        static UnsupportedOperationException no() { return new UnsupportedOperationException("not modelled"); }
        public boolean hasCompletedTask(Object t, int l, int i) { throw no(); }
        public void finishTask(Player p, Object t, int l, int i) { throw no(); }
        public void transformNPC(int id) { throw no(); }
        public Stub getCombatPulse() { throw no(); }
        public boolean isAttacking() { throw no(); }
        public boolean isUnlocked(Object e) { throw no(); }
        public void unlock(Object e) { throw no(); }
        public void clear() { throw no(); }
        public Stub getDiary(Object t) { throw no(); }
        public boolean isComplete(int l, int i) { throw no(); }
        public void updateTask(Player p, int l, int i, boolean b) { throw no(); }
    }
    // Compile-only members of Emotes' other overrides (never run here).
    public void debug(String s) { throw new UnsupportedOperationException("debug"); }
    public Stub getAchievementDiaryManager() { throw new UnsupportedOperationException("getAchievementDiaryManager"); }
    public Stub getAppearance() { throw new UnsupportedOperationException("getAppearance"); }
    public core.game.world.map.Direction getDirection() { throw new UnsupportedOperationException("getDirection"); }
    public Stub getEmoteManager() { throw new UnsupportedOperationException("getEmoteManager"); }
    public Stub getPulseManager() { throw new UnsupportedOperationException("getPulseManager"); }
    public Object getRights() { throw new UnsupportedOperationException("getRights"); }
    public boolean inCombat() { throw new UnsupportedOperationException("inCombat"); }
}
