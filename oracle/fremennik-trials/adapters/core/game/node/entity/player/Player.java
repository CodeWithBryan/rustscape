package core.game.node.entity.player;

import core.game.world.map.Location;
import java.util.Map;
import oracle.W;

/** Adapter: the case's player ("player" in the state, oracle.W). Not a port. */
public class Player extends core.game.node.entity.Entity {
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter(this);
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills(this);
    private final core.game.container.Container inventory = new core.game.container.Container("inventory", W.inventory);
    private final core.game.container.Container equipment = new core.game.container.Container("equipment", W.equipment);
    private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries = new core.game.node.entity.player.link.diary.AchievementDiaryManager();
    private final core.game.node.entity.player.link.music.MusicPlayer music = new core.game.node.entity.player.link.music.MusicPlayer();
    private final core.game.node.entity.player.link.PacketDispatch dispatch = new core.game.node.entity.player.link.PacketDispatch();
    private final core.game.node.entity.player.link.InterfaceManager interfaces = new core.game.node.entity.player.link.InterfaceManager();
    @Override protected Map<String, Object> attrs() { return W.attributes; }
    @Override public Location getLocation() { return W.location; }
    @Override public Location location() { return W.location; }
    @Override public void setLocation(Location l) { W.location = l; }
    @Override public boolean isActive() { return !W.flag("inactive"); }
    @Override public boolean isPlayer() { return true; }
    @Override public boolean isTeleBlocked() { return W.flag("teleBlocked"); }
    @Override public core.game.node.entity.skill.Skills getSkills() { return skills; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public core.game.container.Container getInventory() { return inventory; }
    public core.game.container.Container getEquipment() { return equipment; }
    public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    public core.game.node.entity.player.link.music.MusicPlayer getMusicPlayer() { return music; }
    public core.game.node.entity.player.link.PacketDispatch getPacketDispatch() { return dispatch; }
    public core.game.node.entity.player.link.InterfaceManager getInterfaceManager() { return interfaces; }
    public String getUsername() { Object u = W.get("username"); return u == null ? "fremmy" : (String) u; }
    public boolean isMale() { return !Boolean.FALSE.equals(W.get("male")); }
    public void sendMessage(String message) { W.emit("message", message); }
    public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository() { return new core.game.node.entity.player.link.quest.QuestRepository(); }
    public void fullRestore() { W.emit("fullRestore", "player"); }
}
