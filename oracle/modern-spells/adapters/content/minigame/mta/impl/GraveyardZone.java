package content.minigame.mta.impl;
import core.game.node.item.Item;
/** Adapter: BoneType's constants in their pinned order (6904..6907) and forItem. */
public final class GraveyardZone {
    public enum BoneType {
        FIRST(6904), SECOND(6905), THIRD(6906), FOURTH(6907);
        private final int id;
        BoneType(int id) { this.id = id; }
        public static BoneType forItem(Item item) { for (BoneType t : values()) if (t.id == item.getId()) return t; return null; }
    }
}
