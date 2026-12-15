package core.game.node.entity.player;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.Entity;
import core.game.node.entity.impl.PulseManager;
import core.game.node.entity.impl.WalkingQueue;
import core.game.node.entity.player.link.InterfaceManager;
import core.game.node.entity.player.link.PacketDispatch;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import oracle.W;
/**
 * Adapter: one case player (its index). Its hash code is the case's declared identity hash (the HashMaps of
 * PlunderData are keyed by Player); every read and call is recorded and answered from the declared state.
 */
public final class Player extends Entity {
    public final int index;
    private final Skills skills;
    private final WalkingQueue walkingQueue;
    private final PulseManager pulseManager;
    private final InterfaceManager interfaceManager;
    private final PacketDispatch packetDispatch;
    private final DialogueInterpreter dialogueInterpreter;
    public Player(int index) {
        this.index = index;
        skills = new Skills(this);
        walkingQueue = new WalkingQueue(this);
        pulseManager = new PulseManager(this);
        interfaceManager = new InterfaceManager(this);
        packetDispatch = new PacketDispatch(this);
        dialogueInterpreter = new DialogueInterpreter(this);
    }
    @Override public int hashCode() { return W.number(W.player(index), "hash"); }
    @Override public boolean equals(Object o) { return o == this; }
    public Skills getSkills() { return skills; }
    public WalkingQueue getWalkingQueue() { return walkingQueue; }
    @Override public PulseManager getPulseManager() { return pulseManager; }
    public InterfaceManager getInterfaceManager() { return interfaceManager; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    @Override public Location getLocation() {
        W.emit("location", index);
        return W.location(W.player(index).get("location"));
    }
    @SuppressWarnings("unchecked")
    public void setLocation(Location location) {
        W.emit("setLocation", index, W.loc(location));
        W.player(index).put("location", W.loc(location));
    }
    public boolean faceLocation(Location location) {
        W.emit("faceLocation", index, W.loc(location));
        return true;
    }
    public String getUsername() {
        W.emit("username", index);
        return (String) W.player(index).get("username");
    }
}
