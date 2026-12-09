package core.game.node.entity.player;
import core.game.node.entity.Entity;
import oracle.W;
// The owner: its attributes (the case's in-cutscene and wolf-dial) and its packet dispatch.
public class Player extends Entity {
    public final java.util.Map<String, Object> attributes = new java.util.HashMap<>();
    @SuppressWarnings("unchecked")
    public void setAttribute(String name, Object value) { W.emit("set_attribute", key, name, value); attributes.put(name, value); }
    public <T> T getAttribute(String name, T fail) { Object v = attributes.get(name); return v == null ? fail : (T) v; }
    public core.game.container.Container getInventory() { return new core.game.container.Container(key, "inventory"); }
    public core.game.container.Container getBank() { return new core.game.container.Container(key, "bank"); }
    public core.game.container.Container getEquipment() { return new core.game.container.Container(key, "equipment"); }
    public content.global.skill.summoning.familiar.FamiliarManager getFamiliarManager() { return new content.global.skill.summoning.familiar.FamiliarManager(this); }
    public AchievementDiaryManager getAchievementDiaryManager() { return new AchievementDiaryManager(); }
    public static final class AchievementDiaryManager {
        public void finishTask(Player player, core.game.node.entity.player.link.diary.DiaryType type, int level, int task) {
            W.emit("finish_diary", player.key, type.ordinal(), level, task);
        }
    }
    public void sendMessage(String text) { W.emit("message", key, text); }
    public DialogueInterpreter getDialogueInterpreter() { return new DialogueInterpreter(this); }
    public static final class DialogueInterpreter {
        private final Player p;
        DialogueInterpreter(Player p) { this.p = p; }
        public boolean close() { W.emit("close_dialogue", p.key); return true; }
    }
    public Settings getSettings() { return new Settings(this); }
    public static final class Settings {
        private final Player p;
        Settings(Player p) { this.p = p; }
        public double getRunEnergy() { W.emit("run_energy", p.key); return W.number("runEnergy", 50); }
        public void updateRunEnergy(double amount) { W.emit("update_run_energy", p.key, W.bits(amount)); }
    }
    public Dispatch getPacketDispatch() { return new Dispatch(this); }
    public static final class Dispatch {
        private final Player p;
        Dispatch(Player p) { this.p = p; }
        public void sendMessage(String text) { W.emit("message", p.key, text); }
        public void sendMessages(String... messages) { for (String m : messages) sendMessage(m); }
        public void sendPositionedGraphic(int id, int height, int delay, core.game.world.map.Location l) {
            W.emit("positioned_graphic", id, height, delay, l.getX(), l.getY(), l.getZ());
        }
    }
}
