package core.game.node.entity.player;
import core.game.container.Container;
import core.game.event.Event;
import core.game.event.LitLightSourceEvent;
import core.game.node.entity.Entity;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Skills skills = new Skills();
    private final Container inventory = new Container();
    @Override public int getId() { return 0; }
    public boolean animate(Animation animation) {
        W.emit("playerAnimate", animation.getId(), animation.getDelay(), animation.getPriority() == null ? null : animation.getPriority().name());
        return true;
    }
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public void sendMessage(String message) { W.emit("message", message); }
    /** The declared location; its region and distance answers are declared too. */
    public Location getLocation() { return Location.ofPlayer(); }
    /** Only LitLightSourceEvent is dispatched here. */
    public void dispatch(Event event) { W.emit("dispatch", ((LitLightSourceEvent) event).getLitLightSourceId()); }
}
