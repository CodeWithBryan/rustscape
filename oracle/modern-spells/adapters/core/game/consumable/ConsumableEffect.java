package core.game.consumable;
import oracle.W;
/** Adapter: a potion's effect, recorded on the entity it activates on ("potionEffect", the Consumables name). */
public final class ConsumableEffect {
    private final String name;
    public ConsumableEffect(String name) { this.name = name; }
    public void activate(core.game.node.entity.player.Player player) { W.emitAs(player, "potionEffect", name); }
}
