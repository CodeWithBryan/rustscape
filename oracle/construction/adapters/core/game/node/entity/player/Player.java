package core.game.node.entity.player;

import content.global.skill.construction.HouseManager;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;

/** Adapter: the player members construction reads; levels come from the case. */
public class Player extends core.game.node.entity.Entity {
    private final Skills skills = new Skills();
    private HouseManager house = new HouseManager();
    public Player() { location = Location.create(3200, 3200, 0); }
    public Skills getSkills() { return skills; }
    public HouseManager getHouseManager() { return house; }
    public void resetHouse() { house = new HouseManager(); }
    public void debug(String message) { oracle.W.emit("debug", message); }
    public void lock(int ticks) { oracle.W.emit("lock", ticks); }
    public void unlock() { oracle.W.emit("unlock"); }
    public boolean isStaff() { throw oracle.W.unreached("Player.isStaff"); }
    public boolean isAdmin() { throw oracle.W.unreached("Player.isAdmin"); }
    public <T> T getAttribute(String key, T fail) { throw oracle.W.unreached("Player.getAttribute"); }
    public void setAttribute(String key, Object value) { throw oracle.W.unreached("Player.setAttribute"); }
    public boolean animate(core.game.world.update.flag.context.Animation animation) { throw oracle.W.unreached("Player.animate"); }
    public Properties getProperties() { throw oracle.W.unreached("Player.getProperties"); }
    public PacketDispatch getPacketDispatch() { throw oracle.W.unreached("Player.getPacketDispatch"); }
    public InterfaceManager getInterfaceManager() { throw oracle.W.unreached("Player.getInterfaceManager"); }
    public DialogueInterpreter getDialogueInterpreter() { throw oracle.W.unreached("Player.getDialogueInterpreter"); }
    public MusicPlayer getMusicPlayer() { throw oracle.W.unreached("Player.getMusicPlayer"); }
    public core.game.container.Container getInventory() { throw oracle.W.unreached("Player.getInventory"); }
    public PulseManager getPulseManager() { throw oracle.W.unreached("Player.getPulseManager"); }
    public SkullManager getSkullManager() { throw oracle.W.unreached("Player.getSkullManager"); }

    public static class Properties { public void setTeleportLocation(Location l) { throw oracle.W.unreached("setTeleportLocation"); } }
    public static class PacketDispatch {
        public void sendMessage(String m) { throw oracle.W.unreached("sendMessage"); }
        public void sendString(String s, int i, int c) { throw oracle.W.unreached("sendString"); }
    }
    public static class InterfaceManager {
        public void openComponent(int id) { throw oracle.W.unreached("openComponent"); }
        public void open(core.game.component.Component c) { throw oracle.W.unreached("open"); }
        public boolean close() { throw oracle.W.unreached("close"); }
    }
    public static class DialogueInterpreter {
        public void sendDialogues(int id, core.game.dialogue.FacialExpression e, String... lines) { throw oracle.W.unreached("sendDialogues"); }
    }
    public static class MusicPlayer { public void unlock(int id, boolean b) { throw oracle.W.unreached("MusicPlayer.unlock"); } }
    public static class PulseManager { public void run(core.game.system.task.Pulse p) { throw oracle.W.unreached("PulseManager.run"); } }
    public static class SkullManager { public boolean isSkulled() { throw oracle.W.unreached("isSkulled"); } }
}
