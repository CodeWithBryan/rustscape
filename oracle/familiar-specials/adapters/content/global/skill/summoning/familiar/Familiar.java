package content.global.skill.summoning.familiar;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.combat.equipment.WeaponInterface;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.entity.skill.SkillBonus;
import core.game.world.map.Location;
import core.plugin.Plugin;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
// The familiar framework the classes extend (world/familiars has its own corpus): the constructor records its
// arguments, the members the classes call record one event each and answer from the case.
public abstract class Familiar extends NPC implements Plugin<Object> {
    protected final Player owner;
    protected final List<SkillBonus> boosts = new ArrayList<>(20);
    protected boolean charged = W.flag("charged");
    public Familiar(Player owner, int id, int ticks, int pouchId, int specialCost) {
        this(owner, id, ticks, pouchId, specialCost, WeaponInterface.STYLE_DEFENSIVE);
    }
    public Familiar(Player owner, int id, int ticks, int pouchId, int specialCost, int attackStyle) {
        super(id, null);
        this.owner = owner;
        key = "f";
        location = W.location("f");
        if (owner != null) W.emit("familiar", id, ticks, pouchId, specialCost, attackStyle);
    }
    public abstract Familiar construct(Player owner, int id);
    protected abstract boolean specialMove(FamiliarSpecial special);
    public abstract int[] getIds();
    public boolean special(FamiliarSpecial special) { return specialMove(special); }
    protected void handleFamiliarTick() { }
    public void tick() { W.emit("npc_tick"); }
    public void familiarTick() { handleFamiliarTick(); }
    public void adjustPlayerBattle(final core.game.node.entity.combat.BattleState state) { }
    public boolean executeSpecialMove(FamiliarSpecial special) { W.emit("execute_special_move", W.key(special.getNode())); return W.flag("execute"); }
    public void dismiss() { W.emit("dismiss"); }
    public List<SkillBonus> getBoosts() { return boosts; }
    protected void configureFamiliar() { }
    public void configure() { configureFamiliar(); }
    public void modifyFarmingReward(content.global.skill.farming.FarmingPatch patch, core.game.node.item.Item reward) { }
    protected String getText() { return ""; }
    public String text() { return getText(); }
    public Player getOwner() { return owner; }
    public boolean isCharged() { W.emit("is_charged"); return charged; }
    public void charge() { W.emit("charge"); charged = true; }
    public void setCharged(boolean charged) { W.emit("set_charged", charged); this.charged = charged; }
    public CombatStyle getCombatStyle() { return CombatStyle.MAGIC; }
    public void init() { W.emit("familiar_init"); }
    public void startFollowing() { W.emit("start_following"); }
    public boolean call() { W.emit("familiar_call"); return true; }
    public boolean isOwnerAttackable() { W.emit("is_owner_attackable"); return W.flag("ownerAttackable"); }
    public Location getSpawnLocation() { W.emit("familiar_spawn_location"); return null; }
    public void visualizeSpecialMove() { W.emit("visualize_special_move"); }
    public boolean canCombatSpecial(Entity target) { W.emit("can_combat_special", W.key(target)); return W.combatable(target); }
    public boolean canCombatSpecial(Entity target, boolean message) { W.emit("can_combat_special", W.key(target), message); return W.combatable(target); }
    public boolean canAttack(Entity target) { W.emit("can_attack", W.key(target)); return W.flag("canAttack"); }
    public void sendFamiliarHit(Entity target, int maxHit, core.game.world.update.flag.context.Graphics graphics) {
        W.emit("send_familiar_hit", W.key(target), maxHit, graphics == null ? null : W.gfx(graphics));
    }
    public void sendFamiliarHit(Entity target, int maxHit) { sendFamiliarHit(target, maxHit, null); }
    public void projectile(Entity target, int projectileId) { W.emit("familiar_projectile", W.key(target), projectileId); }
    private core.game.node.entity.combat.CombatSwingHandler combatHandler;
    public void setCombatHandler(core.game.node.entity.combat.CombatSwingHandler handler) { combatHandler = handler; }
    public core.game.node.entity.combat.CombatSwingHandler getCombatHandler() { return combatHandler; }
        public Plugin<Object> newInstance(Object arg) throws Throwable { return this; }
    public core.game.world.update.flag.context.Animation getViewAnimation() { return null; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
