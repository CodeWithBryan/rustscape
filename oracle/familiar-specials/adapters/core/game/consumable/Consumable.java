package core.game.consumable;
// getHealthEffectValue(player): recorded; the case's "health".
public class Consumable {
    public int getHealthEffectValue(core.game.node.entity.player.Player player) { oracle.W.emit("health_effect", player.key); return oracle.W.number("health", 0); }
}
