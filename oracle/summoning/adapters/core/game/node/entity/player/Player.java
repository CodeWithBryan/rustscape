package core.game.node.entity.player;
import content.global.skill.summoning.familiar.FamiliarManager;
import core.game.component.Component;
import core.game.event.Event;
import core.game.event.SummoningPointsRechargeEvent;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final FamiliarManager familiars = new FamiliarManager();
    @Override public int getId() { return 0; }
    public boolean animate(Animation animation) {
        W.emit("playerAnimate", animation.getId(), animation.getDelay(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
    public boolean visualize(Animation animation, Graphics graphics) {
        W.emit("visualize", animation.getId(), graphics.getId(), graphics.getHeight(), graphics.getDelay());
        return true;
    }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void dispatch(Event event) {
        if (event instanceof SummoningPointsRechargeEvent) {
            W.emit("dispatch", "SummoningPointsRechargeEvent", ((SummoningPointsRechargeEvent) event).getObelisk().getId());
        } else {
            W.emit("dispatch", event.getClass().getName());
        }
    }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public FamiliarManager getFamiliarManager() { return familiars; }
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    /** The case's "attrs" (recorded); "in-cutscene" is the case's "inCutscene" cutscene when it is true. */
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", key);
        if ("in-cutscene".equals(key)) return Boolean.TRUE.equals(W.state.get("inCutscene")) ? (T) new oracle.Cutscene() : fail;
        org.json.simple.JSONObject attrs = (org.json.simple.JSONObject) W.state.get("attrs");
        Object v = attrs == null ? null : attrs.get(key);
        return v == null ? fail : (T) v;
    }
    /** Recorded and kept in the case's "attrs" (a "/save:" key without its prefix, as GameAttributes stores it). */
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        org.json.simple.JSONObject attrs = (org.json.simple.JSONObject) W.state.get("attrs");
        if (attrs == null) { attrs = new org.json.simple.JSONObject(); W.state.put("attrs", attrs); }
        attrs.put(key.startsWith("/save:") ? key.substring(6) : key, value);
    }
    // Compile-only (FluffyCutscene and FluffyDialogue): each throws.
    public void lock() { throw new UnsupportedOperationException("not modelled"); }
    public void unlock() { throw new UnsupportedOperationException("not modelled"); }
    public void removeAttribute(String key) { throw new UnsupportedOperationException("not modelled"); }
    /** The case's "loc" ([x, y, z]); compile-only (it throws) for a case without one. */
    public core.game.world.map.Location getLocation() {
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) W.state.get("loc");
        if (l == null) throw new UnsupportedOperationException("not modelled");
        return new core.game.world.map.Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    public Locks getLocks() { throw new UnsupportedOperationException("not modelled"); }
    public static final class Locks { public void lockMovement(int ticks) { throw new UnsupportedOperationException("not modelled"); } }
    /** Adapter: the declared inventory, a map of amounts ("held"); as a Container, the declared slots ("inventory"). */
    public static final class Inventory extends core.game.container.Container {
        public Inventory() { super("inventory"); }
        /** At least the amount is held (also for an amount of zero or less). */
        public boolean containsItem(Item item) { W.emit("contains", item.getId(), item.getAmount()); return W.amount(item.getId()) >= item.getAmount(); }
        /** Each item is removed when at least its amount is held; the answer is whether every one was. */
        public boolean remove(Item... items) {
            boolean all = true;
            org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
            for (Item item : items) {
                ids.add(W.list(item.getId(), item.getAmount()));
                if (!W.take(item.getId(), item.getAmount())) all = false;
            }
            W.emit("remove", ids, all);
            return all;
        }
        /** Recorded; true when the case's "space" (absent: true) says so. */
        public boolean hasSpaceFor(Item item) { W.emit("hasSpaceFor", item.getId(), item.getAmount()); return !Boolean.FALSE.equals(W.state.get("space")); }
        /** Compile-only (Pets.hasPet, which no case calls). */
        public boolean containsAtLeastOneItem(int id) { throw new UnsupportedOperationException("not modelled"); }
        /** An addition always succeeds. */
        public boolean add(Item item) { W.give(item.getId(), item.getAmount()); W.emit("add", item.getId(), item.getAmount()); return true; }
    }
    public static final class PacketDispatch {
        /** The original returns at once for a null message: nothing is recorded. */
        public void sendMessage(String message) { if (message != null) W.emit("message", message); }
        @SuppressWarnings("unchecked")
        public void sendRunScript(int id, String string, Object... objects) {
            org.json.simple.JSONArray args = new org.json.simple.JSONArray();
            for (Object o : objects) args.add(o);
            W.emit("runScript", id, string, args);
        }
        public void sendIfaceSettings(int hash, int child, int iface, int offset, int length) { W.emit("ifaceSettings", hash, child, iface, offset, length); }
        /** The original copies the animation and flags the object's chunk: a null object throws on getLocation(). */
        public void sendSceneryAnimation(Scenery object, Animation animation) {
            animation = new Animation(animation.getId(), animation.getDelay(), animation.getPriority());
            core.game.world.map.Location l = object.getLocation();
            W.emit("sceneryAnimation", object.getId(), l.getX(), l.getY(), l.getZ(), animation.getId(), animation.getDelay(),
                   animation.getPriority() == null ? null : animation.getPriority().name());
        }
    }
    public static final class InterfaceManager {
        public Component open(Component component) { W.emit("open", component.getId()); return component; }
        public boolean close() { W.emit("close"); return true; }
        /** Compile-only (FluffyDialogue). */
        public void openTab(Component component) { throw new UnsupportedOperationException("not modelled"); }
    }
}
