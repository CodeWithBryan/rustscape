package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: an NPC of the case, with its declared visibility; the base movement destination and drops are recorded. */
public class NPC extends Entity {
    protected int walkRadius = 11;
    /** new NPC(id): ImpBoxListener's imp for openDialogue. */
    public NPC(int id) { this(id, null); }
    public NPC(int id, Location location) { super(null, location); this.id = id; this.originalId = id; this.behavior = NPCBehavior.forId(id); }
    /** The NPC's behaviour (NPCBehavior.forId(id) at construction, as the original). */
    public NPCBehavior behavior;
    private int originalId;
    private Boolean invisible;
    public int getOriginalId() { return originalId; }
    /** transform(id): the id changes (the definition, size and TypeSwap mask are the host's). */
    public NPC transform(int id) { W.emit("transform", W.label(this), id); this.id = id; return this; }
    public void reTransform() { W.emit("reTransform", W.label(this)); this.id = originalId; }
    public void setInvisible(boolean invisible) { W.emit("setInvisible", W.label(this), invisible); this.invisible = invisible; }
    public void setNeverWalks(boolean never) { W.emit("neverWalks", W.label(this), never); }
    public void setRespawnTicks(int ticks) { W.emit("respawnTicks", W.label(this), ticks); }
    public void setRespawn(boolean respawn) { W.emit("respawn", W.label(this), respawn); }
    public int getWalkRadius() { return walkRadius; }
    public void setWalkRadius(int radius) { W.emit("walkRadius", W.label(this), radius); walkRadius = radius; }
    private boolean cleared;
    /** NPC.create(id, location): a plain NPC added to the case's NPCs (its label is its index). */
    public static NPC create(int id, Location location) {
        NPC npc = new NPC(id, location);
        W.npcs.add(npc);
        W.emit("npcCreate", W.label(npc), id, W.loc(location));
        return npc;
    }
    /** init(): recorded, then behavior.onCreation(this) (the original's last step). */
    public void init() { W.emit("npcInit", W.label(this)); behavior.onCreation(this); }
    /** clear(): recorded; the NPC is inactive from then on. */
    public void clear() { W.emit("npcClear", W.label(this)); cleared = true; }
    @Override public boolean isActive() { return !cleared; }
    @Override public boolean isInvisible() { W.emit("invisible", W.label(this)); return invisible != null ? invisible : W.npcFlag(this, "invisible"); }
    protected Location getMovementDestination() { W.emit("baseDestination", W.label(this)); return W.npcLocation(this, "base"); }
    public void handleDrops(Player p, Entity killer) { W.emit("baseDrops", W.label(this)); }
    public void checkImpact(core.game.node.entity.combat.BattleState state) { W.emit("baseCheckImpact", W.label(this)); }
    public void tick() { W.emit("baseTick", W.label(this)); }
    /** The declared definition name (the case's "npcNames"), or the node's own when none are declared. */
    @Override public String getName() { return W.state.get("npcNames") == null ? name : W.name("npcNames", id); }
    public boolean isAttackable(Entity entity, core.game.node.entity.combat.CombatStyle style, boolean message) { return true; }
    public boolean isIgnoreAttackRestrictions(Entity victim) { return false; }
    public int walkRadius() { return walkRadius; }
    /** Recorded in the impling cases only (the trap tables construct NPCs that set it). */
    public void setWalks(boolean walks) { if (W.flag("implings") || W.flag("puro")) W.emit("walks", W.label(this), walks); }
    public boolean isWalks() { return true; }
    public boolean isNeverWalks() { return false; }
    public boolean isRespawn() { return false; }
    public void updateLocation(Location last) {}
}
