package content.global.skill.fishing;
import core.game.node.item.Item;
// The Fish constants the classes name, with their item ids and experience (spliced from the pinned Fish.kt), getItem
// and forItem.
public enum Fish {
    /* FISH */;
    private final int id; private final double experience;
    Fish(int id, double experience) { this.id = id; this.experience = experience; }
    public double getExperience() { return experience; }
    public Item getItem() { return new Item(id); }
    public static Fish forItem(Item item) {
        for (Fish f : values()) if (f.id == item.getId()) return f;
        return null;
    }
}
