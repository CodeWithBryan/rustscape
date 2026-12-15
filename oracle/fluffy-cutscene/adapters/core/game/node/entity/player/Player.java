package core.game.node.entity.player;
import content.global.skill.summoning.familiar.FamiliarManager;
import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case (labelled "player"). */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final FamiliarManager familiars = new FamiliarManager();
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    @Override public int getId() { return 0; }
    public Skills getSkills() { return skills; }
    public Inventory getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public FamiliarManager getFamiliarManager() { return familiars; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    /** The case's "loc" ([x, y, z]), a plain read. */
    @Override public Location getLocation() {
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) W.state.get("loc");
        return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) { W.emit("getAttribute", key); return fail; }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, W.label(value)); }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); }
    /** Adapter: the declared inventory, a map of amounts ("held"). */
    public static final class Inventory {
        public boolean containsItem(Item item) { W.emit("contains", item.getId(), item.getAmount()); return W.amount(item.getId()) >= item.getAmount(); }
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
        public boolean hasSpaceFor(Item item) { W.emit("hasSpaceFor", item.getId(), item.getAmount()); return true; }
        public boolean add(Item item) { W.emit("add", item.getId(), item.getAmount()); return true; }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { if (message != null) W.emit("message", message); }
    }
    public static final class InterfaceManager {
        public void openTab(Component component) { W.emit("openTab", component.getId()); }
    }
}
