package core.game.node.entity.combat.equipment;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.combat.CombatSwingHandler;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
// The titans' attacks (their arguments unread here); getStyle records one event and answers the case's
// "currentStyle" (a CombatStyle name, or null).
public class SwitchAttack {
    public SwitchAttack(CombatSwingHandler handler, Animation animation) { }
    public SwitchAttack(CombatSwingHandler handler, Animation animation, Graphics start, Graphics end, core.game.node.entity.impl.Projectile projectile) { }
    public CombatStyle getStyle() {
        W.emit("handler_current_style");
        Object v = W.state.get("currentStyle");
        return v == null ? null : CombatStyle.valueOf((String) v);
    }
}
