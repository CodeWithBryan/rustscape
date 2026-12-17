package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.PacketDispatch;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the player's location and attributes from the case's state, its calls recorded. */
public final class Player extends Entity {
    private final PacketDispatch dispatch = new PacketDispatch();
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills();
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return W.player(); }
    public PacketDispatch getPacketDispatch() { return dispatch; }
    private final core.game.node.entity.impl.Properties properties = new core.game.node.entity.impl.Properties();
    public core.game.node.entity.impl.Properties getProperties() { return properties; }
    private final core.game.dialogue.DialogueInterpreter dialogues = new core.game.dialogue.DialogueInterpreter();
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return dialogues; }
    private final core.game.node.entity.player.link.InterfaceManager interfaces = new core.game.node.entity.player.link.InterfaceManager();
    public core.game.node.entity.player.link.InterfaceManager getInterfaceManager() { return interfaces; }
    private final core.game.container.Container inventory = new core.game.container.Container();
    public core.game.container.Container getInventory() { return inventory; }
    private final core.game.container.impl.BankContainer bank = new core.game.container.impl.BankContainer();
    public core.game.container.impl.BankContainer getBank() { return bank; }
    private final core.game.node.entity.player.link.appearance.Appearance appearance = new core.game.node.entity.player.link.appearance.Appearance();
    public core.game.node.entity.player.link.appearance.Appearance getAppearance() { return appearance; }
    private final core.game.node.entity.impl.WalkingQueue walkingQueue = new core.game.node.entity.impl.WalkingQueue();
    public core.game.node.entity.impl.WalkingQueue getWalkingQueue() { return walkingQueue; }
    private final core.game.container.impl.EquipmentContainer equipment = new core.game.container.impl.EquipmentContainer();
    public core.game.container.impl.EquipmentContainer getEquipment() { return equipment; }
    private final core.game.node.entity.combat.ImpactHandler impactHandler = new core.game.node.entity.combat.ImpactHandler();
    public core.game.node.entity.combat.ImpactHandler getImpactHandler() { return impactHandler; }
    /** sendMessages(message): the packet dispatch's sendMessage. */
    public void sendMessage(String message) { dispatch.sendMessage(message); }
    public void moveStep() { W.emit("moveStep"); }
    /** The case's "username" ("Player" when it names none). */
    public String getUsername() { Object v = W.state.get("username"); return v == null ? "Player" : (String) v; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key) {
        W.emit("getAttribute", key);
        return (T) W.attribute(key.replace("/save:", ""));
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", key);
        Object v = W.attribute(key.replace("/save:", ""));
        return v == null ? fallback : (T) v;
    }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, W.value(value)); W.setAttribute(key.replace("/save:", ""), value); }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); W.setAttribute(key, null); }
}
