package content.minigame.mta.impl;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: Shapes.forItem is recorded and answered by the case ("shape": null, a shape or "BONUS"); the zone's points are recorded. */
public final class EnchantingZone {
    public enum Shapes {
        CUBE, CYLINDER, ICOSAHEDRON, PENTAMID, DRAGONSTONE;
        public static Shapes forItem(Item item) {
            W.emit("shapeFor", item.getId());
            Object shape = W.state.get("shape");
            if (shape == null) return null;
            if ("BONUS".equals(shape)) return BONUS_SHAPE;
            return valueOf((String) shape);
        }
    }
    public static Shapes BONUS_SHAPE = Shapes.DRAGONSTONE;
    public static final EnchantingZone ZONE = new EnchantingZone();
    public void incrementPoints(Player player, int index, int points) { W.emit("mtaPoints", index, points); }
}
