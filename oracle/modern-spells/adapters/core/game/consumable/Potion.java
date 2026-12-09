package core.game.consumable;
import core.game.node.item.Item;
/** Adapter: a potion of the case: its ids and getDose (the pinned body), its effect recorded. */
public final class Potion extends Consumable {
    private final int[] ids; private final ConsumableEffect effect;
    public Potion(int[] ids, String name) { this.ids = ids; this.effect = new ConsumableEffect(name); }
    public int getDose(Item potion) {
        for (int i = 0; i < ids.length; i++)
            if (ids[i] == potion.getId()) return ids.length - i;
        return Integer.parseInt(potion.getName().replaceAll("[^\\d.]", ""));
    }
    public int[] getIds() { return ids; }
    public ConsumableEffect getEffect() { return effect; }
}
