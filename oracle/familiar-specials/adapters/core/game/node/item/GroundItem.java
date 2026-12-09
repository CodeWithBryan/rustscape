package core.game.node.item;
import oracle.W;
// A ground item GroundItemManager.create made (key "g"; isActive records and answers false when the case declares
// groundGone), or the ash FireMakingPulse.getAsh makes (key "ash").
public class GroundItem extends Item {
    public GroundItem(int id, int amount, String key) { super(id, amount); this.key = key; }
    public boolean isActive() { W.emit("ground_active", key); return !W.flag("groundGone"); }
}
