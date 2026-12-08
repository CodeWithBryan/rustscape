package content.global.skill.crafting.gem;
import core.game.node.item.Item;
// The Gems constants' uncut items (spliced from the pinned Gems.java).
public enum Gems {
    /* GEMS */;
    private final int uncut;
    Gems(int uncut) { this.uncut = uncut; }
    public Item getUncut() { return new Item(uncut); }
}
