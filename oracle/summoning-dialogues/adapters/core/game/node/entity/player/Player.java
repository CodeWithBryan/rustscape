package core.game.node.entity.player;
import content.global.skill.summoning.familiar.FamiliarManager;
import core.game.container.Container;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.entity.player.link.PacketDispatch;
import core.game.node.entity.player.link.TeleportManager;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** The case's player: its services record their calls or answer from the case. */
public class Player extends core.game.node.entity.Entity {
    public boolean teleportAllowed = true;
    private final PacketDispatch dispatch = new PacketDispatch();
    private final FamiliarManager familiars = new FamiliarManager();
    private final TeleportManager teleporter = new TeleportManager();
    private final Skills skills = new Skills();
    private final Container inventory = new Container();
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    public Player(String key) { super(key, -1); }
    public PacketDispatch getPacketDispatch() { return dispatch; }
    public void sendMessage(String message) { W.emit("sendMessage", message); }
    public FamiliarManager getFamiliarManager() { return familiars; }
    public TeleportManager getTeleporter() { return teleporter; }
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public boolean animate(Animation animation) { W.emit("animate", animation.id); return true; }
    public void teleport(Location location) { W.emit("playerTeleport", location.list()); }
}
