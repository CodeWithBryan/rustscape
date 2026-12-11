package core.game.node.entity.player;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.combat.equipment.WeaponInterface;
import core.game.node.entity.lock.Lock;
import core.game.node.entity.player.link.HintIconManager;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import java.util.HashMap;
import java.util.TreeMap;
import kotlin.Unit;
import kotlin.jvm.functions.Function1;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * Adapter: one player of a case, its fields loaded from the declared
 * `players[idx]`: `tokens`, `held` (inventory id -> amount), `equipment`
 * (slot -> id), `energy`, `location`, `movementLocked`, `active`, `style`
 * ([style, bonus type]), `attackAnim`, `space` (hasSpaceFor's answer),
 * `levels` (skill -> static level) and `wields` (whether the wield handler
 * equips). Every write is recorded with the player's index.
 */
public final class Player extends Entity {
    public final int idx;
    public int tokens;
    public final TreeMap<Integer, Integer> held = new TreeMap<>();
    public double energy;
    public boolean movementLocked, space, wields;
    public int style, bonus, attackAnim;
    public final HashMap<Integer, Integer> levels = new HashMap<>();
    public final HashMap<String, Function1<Player, Unit>> logoutListeners = new HashMap<String, Function1<Player, Unit>>() {
        @Override public Function1<Player, Unit> put(String key, Function1<Player, Unit> value) {
            W.emit("putLogout", (long) idx, key);
            return super.put(key, value);
        }
        @Override public Function1<Player, Unit> remove(Object key) {
            W.emit("removeLogout", (long) idx, key);
            return super.remove(key);
        }
    };
    private final Skills skills = new Skills(this);
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter(this);
    private final Inventory inventory = new Inventory();
    private final Equipment equipment = new Equipment();
    private final Settings settings = new Settings();
    private final Locks locks = new Locks();
    private final ImpactHandler impacts = new ImpactHandler(this);
    private final HintIconManager hints = new HintIconManager(this);

    public Player(int idx) {
        this.idx = idx;
        JSONObject s = (JSONObject) ((JSONArray) W.state.get("players")).get(idx);
        load(s);
    }

    /** Declared fields over the current ones (the case's "set" operation too). */
    public void load(JSONObject s) {
        if (s.containsKey("tokens")) tokens = ((Number) s.get("tokens")).intValue();
        if (s.containsKey("held")) {
            held.clear();
            for (Object e : ((JSONObject) s.get("held")).entrySet()) {
                java.util.Map.Entry<?, ?> en = (java.util.Map.Entry<?, ?>) e;
                held.put(Integer.parseInt((String) en.getKey()), ((Number) en.getValue()).intValue());
            }
        }
        if (s.containsKey("equipment")) {
            equipment.slots.clear();
            for (Object e : ((JSONObject) s.get("equipment")).entrySet()) {
                java.util.Map.Entry<?, ?> en = (java.util.Map.Entry<?, ?>) e;
                equipment.slots.put(Integer.parseInt((String) en.getKey()), ((Number) en.getValue()).intValue());
            }
        }
        if (s.containsKey("levels")) {
            for (Object e : ((JSONObject) s.get("levels")).entrySet()) {
                java.util.Map.Entry<?, ?> en = (java.util.Map.Entry<?, ?>) e;
                levels.put(Integer.parseInt((String) en.getKey()), ((Number) en.getValue()).intValue());
            }
        }
        if (s.containsKey("energy")) energy = ((Number) s.get("energy")).doubleValue();
        if (s.containsKey("location")) location = Location.of(s.get("location"));
        if (s.containsKey("movementLocked")) movementLocked = Boolean.TRUE.equals(s.get("movementLocked"));
        if (s.containsKey("active")) active = Boolean.TRUE.equals(s.get("active"));
        if (s.containsKey("space")) space = Boolean.TRUE.equals(s.get("space"));
        if (s.containsKey("wields")) wields = Boolean.TRUE.equals(s.get("wields"));
        if (s.containsKey("style")) {
            JSONArray a = (JSONArray) s.get("style");
            style = ((Number) a.get(0)).intValue();
            bonus = ((Number) a.get(1)).intValue();
        }
        if (s.containsKey("attackAnim")) attackAnim = ((Number) s.get("attackAnim")).intValue();
    }

    @Override public int getId() { return 0; }
    public int level(int skill) { return levels.getOrDefault(skill, 1); }
    @Override public void setLocation(Location l) { W.emit("setLocation", (long) idx, l.json()); location = l; }
    public Skills getSkills() { return skills; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public Inventory getInventory() { return inventory; }
    public Equipment getEquipment() { return equipment; }
    public Settings getSettings() { return settings; }
    public Locks getLocks() { return locks; }
    public ImpactHandler getImpactHandler() { return impacts; }
    public HintIconManager getHintIconManager() { return hints; }
    private final PacketDispatch packets = new PacketDispatch();
    public PacketDispatch getPacketDispatch() { return packets; }
    private final InterfaceManager interfaces = new InterfaceManager();
    public InterfaceManager getInterfaceManager() { return interfaces; }
    private final SavedData saved = new SavedData();
    public SavedData getSavedData() { return saved; }
    private final Properties properties = new Properties();
    public Properties getProperties() { return properties; }
    private final WalkingQueue walking = new WalkingQueue();
    public WalkingQueue getWalkingQueue() { return walking; }
    private final Appearance appearance = new Appearance();
    public Appearance getAppearance() { return appearance; }
    private final PulseManager pulses = new PulseManager();
    public PulseManager getPulseManager() { return pulses; }
    private final MusicPlayer music = new MusicPlayer();
    public MusicPlayer getMusicPlayer() { return music; }

    public void lock(int ticks) { W.emit("lock", (long) idx, ticks); }
    public void lock() { W.emit("lockAll", (long) idx); }
    public void unlock() { W.emit("unlock", (long) idx); }
    public boolean animate(Animation animation) { W.emit("animate", (long) idx, animation.getId()); return true; }
    public boolean visualize(Animation animation, Graphics graphics) {
        W.emit("visualize", (long) idx, animation.getId(), graphics.id, graphics.height);
        return true;
    }
    public void faceLocation(Location l) { W.emit("faceLocation", (long) idx, l.json()); }
    public void sendChat(String text) { W.emit("sendChat", (long) idx, text); }
    public void sendMessages(String... messages) { W.emit("sendMessages", (long) idx, (Object) messages); }

    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", (long) idx, message); }
    }
    public final class InterfaceManager {
        public void open(Component c) { W.emit("openInterface", (long) idx, c.getId()); }
        public void closeChatbox() { W.emit("closeChatbox", (long) idx); }
        public void removeTabs(int... tabs) { W.emit("removeTabs", (long) idx, W.ints(tabs)); }
        public void openTab(int slot, Component c) { W.emit("openTab", (long) idx, slot, c.getId()); }
        public void setViewedTab(int slot) { W.emit("setViewedTab", (long) idx, slot); }
        public void restoreTabs() { W.emit("restoreTabs", (long) idx); }
    }
    public final class SavedData {
        private final ActivityData activity = new ActivityData();
        public ActivityData getActivityData() { return activity; }
    }
    public final class ActivityData {
        public int getWarriorGuildTokens() { return tokens; }
        public void setWarriorGuildTokens(int amount) { W.emit("setTokens", (long) idx, amount); tokens = amount; }
        public void updateWarriorTokens(int amount) { W.emit("updateTokens", (long) idx, amount); tokens += amount; }
    }
    public final class Properties {
        public WeaponInterface.AttackStyle getAttackStyle() { return new WeaponInterface.AttackStyle(style, bonus); }
        public Animation getAttackAnimation() { return new Animation(attackAnim); }
    }
    public final class Settings {
        public double getRunEnergy() { return energy; }
        public void updateRunEnergy(double drain) {
            W.emit("updateRunEnergy", (long) idx, W.bits(drain));
            energy -= drain;
            if (energy < 0) energy = 0.0;
            else if (energy > 100) energy = 100.0;
        }
    }
    public final class Locks {
        private Lock equipmentLock;
        public boolean isMovementLocked() { return movementLocked; }
        public void setEquipmentLock(Lock lock) { W.emit("equipmentLock", (long) idx, lock.message); lock.owner = idx; equipmentLock = lock; }
        public Lock getEquipmentLock() { return equipmentLock; }
    }
    public final class WalkingQueue {
        public void setRunDisabled(boolean disabled) { W.emit("runDisabled", (long) idx, disabled); }
        public void reset() { W.emit("walkingReset", (long) idx); }
        public void addPath(int x, int y) { W.emit("addPath", (long) idx, x, y); }
    }
    public final class Appearance {
        public void setAnimations(Animation a) { W.emit("setAnimations", (long) idx, a.getId()); }
        public void setAnimations() { W.emit("setAnimations", (long) idx, null); }
        public void setStandAnimation(int id) { W.emit("standAnimation", (long) idx, id); }
        public void sync() { W.emit("appearanceSync", (long) idx); }
    }
    public final class PulseManager {
        public void clear() { W.emit("clearPulses", (long) idx); }
    }
    public final class MusicPlayer {
        public void unlock(int id) { W.emit("musicUnlock", (long) idx, id); }
    }
    public final class Inventory {
        public boolean contains(int id, int amount) { return held.getOrDefault(id, 0) >= amount; }
        public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
        public boolean containItems(int... ids) {
            for (int id : ids) if (!contains(id, 1)) return false;
            return true;
        }
        public boolean hasSpaceFor(Item item) { return space; }
        public boolean add(Item item) {
            held.put(item.getId(), held.getOrDefault(item.getId(), 0) + item.getAmount());
            W.emit("add", (long) idx, item.getId(), item.getAmount());
            return true;
        }
        public boolean add(Item item, Player player) {
            held.put(item.getId(), held.getOrDefault(item.getId(), 0) + item.getAmount());
            W.emit("addOrDrop", (long) idx, item.getId(), item.getAmount());
            return true;
        }
        public boolean remove(Item item) {
            int have = held.getOrDefault(item.getId(), 0);
            boolean removed = have >= item.getAmount();
            if (removed) {
                if (have == item.getAmount()) held.remove(item.getId());
                else held.put(item.getId(), have - item.getAmount());
            }
            W.emit("remove", (long) idx, item.getId(), item.getAmount(), removed);
            return removed;
        }
    }
    public final class Equipment {
        public final TreeMap<Integer, Integer> slots = new TreeMap<>();
        public Item get(int slot) { Integer id = slots.get(slot); return id == null ? null : new Item(id); }
        public Item getNew(int slot) { Integer id = slots.get(slot); return new Item(id == null ? 0 : id); }
        public void replace(Item item, int slot) {
            W.emit("equip", (long) idx, slot, item == null ? null : item.getId());
            if (item == null) slots.remove(slot); else slots.put(slot, item.getId());
        }
    }
}
