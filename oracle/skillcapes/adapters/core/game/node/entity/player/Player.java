package core.game.node.entity.player;
import content.global.skill.construction.decoration.pohstorage.StorageState;
import core.game.container.Container;
import core.game.container.impl.EquipmentContainer;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.equipment.WeaponInterface;
import core.game.node.entity.player.link.SpellBookManager;
import core.game.node.entity.player.link.TeleportManager;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Container inventory = new Container("inventory");
    private final EquipmentContainer equipment = new EquipmentContainer();
    private final Container bank = new Container("bank");
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final StorageState storage = new StorageState(this);
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public EquipmentContainer getEquipment() { return equipment; }
    public Container getBank() { return bank; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public StorageState getPOHStorageState() { return storage; }
    public String getName() { W.emit("name"); return (String) W.state.get("name"); }
    public void sendMessage(String message) { W.emit("message", message); }
    public void debug(String message) { W.emit("debug", message); }
    @SuppressWarnings("unchecked")
    public Location getLocation() {
        W.emit("location");
        JSONArray at = (JSONArray) W.state.get("location");
        return Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    private JSONObject attributes() { return (JSONObject) W.state.get("attr"); }
    /** Entity.setAttribute: a "/save:" key is stored under the rest of it. */
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, value);
        attributes().put(key.startsWith("/save:") ? key.substring(6) : key, value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", key);
        Object value = attributes().get(key);
        return value == null ? fallback : (T) value;
    }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); attributes().remove(key); }
    public void incrementAttribute(String key, int amount) { W.emit("incrementAttribute", key, amount); }
    public void dispatch(Object event) { W.emit("dispatch", String.valueOf(event)); }
    public SpellBookManager getSpellBookManager() { return new SpellBookManager(); }
    public Properties getProperties() { return new Properties(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public TeleportManager getTeleporter() { return new TeleportManager(); }
    public <T> T getExtension(Class<T> type) { return null; }
    public static final class Properties { public Object getAutocastSpell() { return null; } }
    public static final class InterfaceManager { public void openTab(core.game.component.Component c) {} }
    /** The case's declared static levels; an unlisted skill is 1, one past the 24 throws as the array would. */
    public static final class Skills {
        public int getStaticLevel(int slot) {
            if (slot < 0 || slot >= 24) throw new ArrayIndexOutOfBoundsException(slot);
            W.emit("staticLevel", slot);
            Object level = ((JSONObject) W.state.get("levels")).get(Integer.toString(slot));
            return level == null ? 1 : ((Number) level).intValue();
        }
        public int getMasteredSkills() { W.emit("mastered"); return W.number("mastered"); }
    }
}
