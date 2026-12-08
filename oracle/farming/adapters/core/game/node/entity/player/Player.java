package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.node.entity.player.link.diary.AchievementDiaryManager;
import core.game.world.map.Location;

public class Player extends Entity {
    private final oracle.W.Inventory inventory = new oracle.W.Inventory();
    private final AchievementDiaryManager diaries = new AchievementDiaryManager();
    private final oracle.W.Familiars familiars = new oracle.W.Familiars();
    public String getUsername() { return (String) oracle.W.state.get("username"); }
    public void sendMessage(String message) { oracle.W.emit("message", message); }
    public boolean isMale() { return oracle.W.flag("male"); }
    public void debug(String message) { oracle.W.emit("debug", message); }
    public void faceLocation(Location location) { oracle.W.emit("face"); }
    public oracle.W.Inventory getInventory() { return inventory; }
    /** A view of the case's bank (no field: one more allocation at start-up moves the identity hashes every case records). */
    public oracle.W.Bank getBank() { return new oracle.W.Bank(); }
    public AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    public oracle.W.Familiars getFamiliarManager() { return familiars; }
    private final oracle.W.Interfaces interfaces = new oracle.W.Interfaces();
    private final oracle.W.Dialogues dialogues = new oracle.W.Dialogues();
    public oracle.W.Interfaces getInterfaceManager() { return interfaces; }
    public oracle.W.Dialogues getDialogueInterpreter() { return dialogues; }
    /** FarmingPatchZone's players: the case's declared "zone" entry for this player (the case's one PLAYER has none). */
    public boolean isArtificial() { return oracle.W.zoneFlag(this, "artificial"); }
    @Override public Location getLocation() {
        int index = oracle.W.zoneIndex(this);
        if (index >= 0) oracle.W.emit("location", index);
        return super.getLocation();
    }
}
