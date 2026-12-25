package core.game.node.entity.player;
import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: the one player of a case (labelled "player"); every call DragonSlayerCutscene and DSNedDialogue make is recorded. */
public final class Player extends Entity {
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final SavedData saved = new SavedData();
    private final core.game.node.entity.player.link.quest.QuestRepository quests = new core.game.node.entity.player.link.quest.QuestRepository();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    @Override public int getId() { return 0; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public SavedData getSavedData() { return saved; }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return quests; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    /** The case's "loc" ([x, y, z]), a plain read. */
    @Override public Location getLocation() {
        org.json.simple.JSONArray l = (org.json.simple.JSONArray) W.state.get("loc");
        return new Location(((Number) l.get(0)).intValue(), ((Number) l.get(1)).intValue(), ((Number) l.get(2)).intValue());
    }
    public void setAttribute(String key, Object value) {
        if (value instanceof Location) {
            Location l = (Location) value;
            W.emit("setAttribute", key, W.list(l.getX(), l.getY(), l.getZ()));
        } else {
            W.emit("setAttribute", key, W.label(value));
        }
    }
    public static final class PacketDispatch {
        public void sendPositionedGraphic(int id, int height, int delay, Location l) {
            W.emit("positionedGraphic", id, height, delay, l.getX(), l.getY(), l.getZ());
        }
        public void sendPositionedGraphics(Graphics g, Location l) {
            W.emit("positionedGraphic", g.getId(), g.getHeight(), g.getDelay(), l.getX(), l.getY(), l.getZ());
        }
    }
    public static final class InterfaceManager {
        public void open(Component component) { W.emit("interfaceOpen", component.getId()); }
        public boolean close() { W.emit("interfaceClose"); return true; }
        public void closeOverlay() { W.emit("closeOverlay"); }
        @SuppressWarnings("unchecked")
        public void removeTabs(int... tabs) {
            org.json.simple.JSONArray all = new org.json.simple.JSONArray();
            for (int t : tabs) all.add(t);
            W.emit("removeTabs", all);
        }
    }
    public static final class SavedData {
        private final QuestData quest = new QuestData();
        public QuestData getQuestData() { return quest; }
    }
    /** Adapter: the Dragon Slayer members; getDragonSlayerAttribute answers the case's "repaired" (absent: false). */
    public static final class QuestData {
        public boolean getDragonSlayerAttribute(String key) {
            W.emit("dsGetAttribute", key);
            return Boolean.TRUE.equals(W.state.get(key));
        }
        public void setDragonSlayerAttribute(String key, boolean value) { W.emit("dsAttribute", key, value); }
        public void setDragonSlayerPlanks(int planks) { W.emit("dsPlanks", planks); }
    }
}
