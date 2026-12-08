package content.global.skill.runecrafting;
import core.game.node.item.Item;
/** Adapter: the pouches and their decayed ids; the rows are the pinned enum's, spliced. */
public enum RunePouch {
    /* RUNE_POUCHES */
    private final Item pouch, decayedPouch;
    RunePouch(Item pouch, int level, int capacity, int cumulativeCapacity, int uses) {
        this.pouch = pouch;
        this.decayedPouch = new Item(pouch.getId() + 1);
    }
    public Item getPouch() { return pouch; }
    public Item getDecayedPouch() { return decayedPouch; }
}
