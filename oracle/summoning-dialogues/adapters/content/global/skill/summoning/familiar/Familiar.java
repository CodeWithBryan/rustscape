package content.global.skill.summoning.familiar;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.world.update.flag.context.Animation;
import core.plugin.Plugin;
import oracle.W;
/** A declared familiar: its owner and whether it is active; startFollowing, call and dismiss are recorded (dismiss empties the owner's manager, as Familiar.dismiss does). The class's overridable members answer the original's defaults. */
public class Familiar extends NPC implements Plugin<Object> {
    public Player owner;
    public boolean active = true;
    public Familiar(String key, int id) { super(key, id); }
    public Familiar(Player owner, int id) { super("familiar", id); this.owner = owner; }
    public Player getOwner() { return owner; }
    public void startFollowing() { W.emit("startFollowing", "@" + key); }
    public boolean call() { W.emit("call", "@" + key); return true; }
    public void dismiss() { W.emit("familiarDismiss", "@" + key); owner.getFamiliarManager().familiar = null; }
    public boolean isActive() { return active; }
    public Familiar construct(Player owner, int id) { return null; }
    protected boolean specialMove(FamiliarSpecial special) { return false; }
    public Animation getViewAnimation() { return null; }
    public int[] getIds() { return new int[0]; }
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable { W.emit("familiarNewInstance", getClass().getSimpleName()); return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
