package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: an NPC of the case, with its declared visibility; the base movement destination and drops are recorded. */
public class NPC extends Entity {
    protected int walkRadius = 11;
    public NPC(int id, Location location) { super(null, location); this.id = id; }
    @Override public boolean isInvisible() { W.emit("invisible", W.label(this)); return W.npcFlag(this, "invisible"); }
    protected Location getMovementDestination() { W.emit("baseDestination", W.label(this)); return W.npcLocation(this, "base"); }
    public void handleDrops(Player p, Entity killer) { W.emit("baseDrops", W.label(this)); }
    public void checkImpact(core.game.node.entity.combat.BattleState state) { W.emit("baseCheckImpact", W.label(this)); }
    public void tick() { W.emit("baseTick", W.label(this)); }
    /** The declared definition name (the case's "npcNames"), or the node's own when none are declared. */
    @Override public String getName() { return W.state.get("npcNames") == null ? name : W.name("npcNames", id); }
    public boolean isAttackable(Entity entity, core.game.node.entity.combat.CombatStyle style, boolean message) { return true; }
    public boolean isIgnoreAttackRestrictions(Entity victim) { return false; }
    public int walkRadius() { return walkRadius; }
    public void setWalks(boolean walks) {}
    public void updateLocation(Location last) {}
}
